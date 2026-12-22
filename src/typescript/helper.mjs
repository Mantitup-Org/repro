// Runs inside Node with the project's own TypeScript. Repro passes this file
// through `--eval`, so it can only import Node's built-in modules directly.
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";

const [task, root, ...args] = process.argv.slice(1);

// Each TypeScript line offers a different way to parse one file.
async function loadParser(config) {
  const require = createRequire(path.join(root, "package.json"));
  const classic = require("typescript");
  if (typeof classic.createSourceFile === "function") {
    return {
      parse: (file, text) => classic.createSourceFile(file, text, classic.ScriptTarget.Latest),
      enumKind: classic.SyntaxKind.EnumDeclaration,
      close() {},
    };
  }
  // 7.0 published its API under "unstable". 7.1 renamed it.
  const load = async (name) => {
    for (const entry of [`typescript/${name}`, `typescript/unstable/${name}`]) {
      try {
        return await import(pathToFileURL(require.resolve(entry)).href);
      } catch (error) {
        if (error.code !== "ERR_PACKAGE_PATH_NOT_EXPORTED") throw error;
      }
    }
    throw new Error(`TypeScript ${classic.version} has no parser Repro can use`);
  };
  const [{ API }, { SyntaxKind }] = await Promise.all([load("sync"), load("ast")]);
  const api = new API({ cwd: root });
  const parse =
    typeof api.createSourceFile === "function"
      ? (file, text) => api.createSourceFile(file, text).sourceFile
      : (file) => {
          // 7.0 only parses files that belong to an open project.
          const snapshot = api.updateSnapshot({ openProjects: [config] });
          const source = snapshot.getProject(config)?.program.getSourceFile(file);
          if (!source) throw new Error(`${file} is not part of ${config}`);
          return source;
        };
  return { parse, enumKind: SyntaxKind.EnumDeclaration, close: () => api.close() };
}

// Configuration files are JSON with comments and trailing commas.
function readConfig(file) {
  const keepStrings = (match, string) => string ?? "";
  const json = fs
    .readFileSync(file, "utf8")
    .replace(/^\uFEFF/, "")
    .replace(/("(?:\\.|[^"\\])*")|\/\/.*|\/\*[\s\S]*?\*\//g, keepStrings)
    .replace(/("(?:\\.|[^"\\])*")|,(?=\s*[}\]])/g, keepStrings);
  return JSON.parse(json);
}

// Print the configuration file and every local one it extends or references.
function configs(start) {
  const seen = new Set();
  const visit = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
    console.log(file);
    const config = readConfig(file);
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
function outline(parser, file) {
  const text = fs.readFileSync(file, "utf8");
  const spans = [];
  const visit = (node, depth) => {
    const list = node.statements ?? (node.kind === parser.enumKind ? undefined : node.members);
    const removable = new Set(list ?? []);
    for (const item of removable) spans.push([depth, item.pos, item.end]);
    node.forEachChild((child) => {
      visit(child, removable.has(child) || list ? depth + 1 : depth);
    });
  };
  visit(parser.parse(file, text), 0);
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
} else if (task === "configs") {
  configs(args[0]);
} else {
  const [file, config] = args;
  const parser = await loadParser(config);
  try {
    outline(parser, file);
  } finally {
    parser.close();
  }
}
