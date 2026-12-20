// Runs inside Node with the project's own TypeScript. Repro passes this file
// through `--eval`, so it can only import Node's built-in modules directly.
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";

const [task, root, ...args] = process.argv.slice(1);

async function loadTypeScript() {
  const require = createRequire(path.join(root, "package.json"));
  const classic = require("typescript");
  if (typeof classic.createSourceFile === "function") {
    return {
      parse: (name, text) => classic.createSourceFile(name, text, classic.ScriptTarget.Latest),
      readConfig: (name, text) => classic.parseConfigFileTextToJson(name, text).config,
      enumKind: classic.SyntaxKind.EnumDeclaration,
      close() {},
    };
  }
  // TypeScript 7 moved its parser out of the main entry point.
  const load = (name) => import(pathToFileURL(require.resolve(name)).href);
  try {
    const [{ API }, { SyntaxKind }] = await Promise.all([
      load("typescript/sync"),
      load("typescript/ast"),
    ]);
    const api = new API();
    return {
      parse: (name, text) => api.createSourceFile(name, text).sourceFile,
      readConfig: (name, text) => api.parseConfigFileTextToJson(name, text).config,
      enumKind: SyntaxKind.EnumDeclaration,
      close: () => api.close(),
    };
  } catch (error) {
    console.error(`This TypeScript version has no parser Repro can use: ${error.message}`);
    process.exit(1);
  }
}

// Print the configuration file and every local one it extends or references.
function configs(ts, start) {
  const seen = new Set();
  const visit = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
    console.log(file);
    const config = ts.readConfig(file, fs.readFileSync(file, "utf8"));
    for (const name of [config?.extends ?? []].flat()) {
      // Anything else names a package, which stays in node_modules.
      if (!/^\.\.?([\\/]|$)/.test(name) && !path.isAbsolute(name)) continue;
      const target = path.resolve(path.dirname(file), name);
      visit(target.endsWith(".json") ? target : `${target}.json`);
    }
    for (const reference of config?.references ?? []) {
      const target = path.resolve(path.dirname(file), reference.path);
      visit(target.endsWith(".json") ? target : path.join(target, "tsconfig.json"));
    }
  };
  visit(path.resolve(start));
}

// Print "depth start end" in UTF-8 bytes for each statement or type member.
// Enum members are left out because removing one would also need its comma.
function outline(ts, file) {
  const text = fs.readFileSync(file, "utf8");
  const spans = [];
  const visit = (node, depth) => {
    const list = node.statements ?? (node.kind === ts.enumKind ? undefined : node.members);
    const removable = new Set(list ?? []);
    for (const item of removable) spans.push([depth, item.pos, item.end]);
    node.forEachChild((child) => {
      visit(child, removable.has(child) || list ? depth + 1 : depth);
    });
  };
  visit(ts.parse(file, text), 0);
  const bytes = (end) => Buffer.byteLength(text.slice(0, end));
  for (const [depth, start, end] of spans) console.log(depth, bytes(start), bytes(end));
}

// Link each package separately. Tools write caches to node_modules, and a
// single link for the whole directory would let them reach the original.
function link(from, to) {
  fs.mkdirSync(to, { recursive: true });
  for (const name of fs.readdirSync(from)) {
    const target = path.join(from, name);
    if (name.startsWith(".") || !fs.statSync(target, { throwIfNoEntry: false })?.isDirectory()) {
      continue;
    }
    fs.symlinkSync(fs.realpathSync(target), path.join(to, name), "junction");
  }
}

if (task === "link") {
  link(root, args[0]);
} else {
  const ts = await loadTypeScript();
  try {
    ({ configs, outline })[task](ts, args[0]);
  } finally {
    ts.close();
  }
}
