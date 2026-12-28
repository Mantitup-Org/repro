// Runs inside Node with the project's own TypeScript. Repro passes this file
// through `--eval`, so it can only import Node's built-in modules directly.
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import readline from "node:readline";
import { pathToFileURL } from "node:url";

const [task, root, ...args] = process.argv.slice(1);
const require = createRequire(path.resolve(root, "package.json"));

/// What a body is replaced with. It returns any type and keeps parameters used.
const STUB = " { throw 0; }";

// Each TypeScript line offers a different way to parse one file.
async function loadParser(config) {
  const classic = require("typescript");
  if (typeof classic.createSourceFile === "function") {
    return {
      parse: (file, text) => classic.createSourceFile(file, text, classic.ScriptTarget.Latest),
      kinds: classic.SyntaxKind,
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
          const snapshot = api.updateSnapshot({ openProjects: [config], fileChanges: { invalidateAll: true } });
          const source = snapshot.getProject(config)?.program.getSourceFile(file);
          if (!source) throw new Error(`${file} is not part of ${config}`);
          return source;
        };
  return { parse, kinds: SyntaxKind, close: () => api.close() };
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

// The configuration file and every local one it extends or references.
function configs(start) {
  const seen = new Set();
  const visit = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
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
  return [...seen];
}

// Lines of "pass depth start end" in UTF-8 bytes, one for each piece of code
// that may be removed or replaced, and "import start end specifier" for each
// relative import. Depth counts the enclosing pieces of the same pass.
function outline(parser, file) {
  const text = fs.readFileSync(file, "utf8");
  const k = parser.kinds;
  const functions = new Set(
    [
      "FunctionDeclaration", "FunctionExpression", "ArrowFunction", "MethodDeclaration",
      "Constructor", "GetAccessor", "SetAccessor",
    ].map((name) => k[name]),
  );
  const elements = new Set(
    [
      "ArrayLiteralExpression", "ArrayBindingPattern", "ObjectBindingPattern", "NamedImports",
      "NamedExports", "TupleType",
    ].map((name) => k[name]),
  );
  const key = (node) => `${node.kind}:${node.pos}:${node.end}`;
  const pieces = new Map();
  const mark = (node, pass, start, end) => {
    if (!pieces.has(key(node))) pieces.set(key(node), []);
    pieces.get(key(node)).push([pass, start, end]);
  };
  const markList = (list, end) => {
    const items = [...(list ?? [])];
    items.forEach((item, i) => {
      mark(item, "list", item.pos, items[i + 1]?.pos ?? list.end ?? end ?? item.end);
    });
  };
  const blank = (node) => /^\s*$/.test(text.slice(node.pos, node.end));

  const lines = [];
  const visit = (node, depths) => {
    // Mark the pieces this node holds before visiting them.
    const statements = node.statements ?? (node.kind === k.EnumDeclaration ? undefined : node.members);
    for (const item of statements ?? []) mark(item, "statement", item.pos, item.end);
    if (functions.has(node.kind) && node.body && text.slice(node.body.pos, node.body.end) !== STUB) {
      const empty = node.body.kind === k.Block && node.body.statements.length === 0;
      if (!empty) mark(node.body, "body", node.body.pos, node.body.end);
    }
    for (const child of node.kind === k.JsxElement || node.kind === k.JsxFragment ? node.children : []) {
      if (child.kind !== k.JsxText || !blank(child)) mark(child, "jsx", child.pos, child.end);
    }
    for (const attribute of node.kind === k.JsxAttributes ? node.properties : []) {
      mark(attribute, "jsx", attribute.pos, attribute.end);
    }
    markList(node.parameters);
    markList(node.typeParameters);
    if (node.kind === k.CallExpression || node.kind === k.NewExpression) markList(node.arguments);
    if (elements.has(node.kind)) markList(node.elements);
    if (node.kind === k.ObjectLiteralExpression) markList(node.properties);
    if (node.kind === k.EnumDeclaration) markList(node.members);
    const specifier = node.moduleSpecifier;
    if (
      (node.kind === k.ImportDeclaration || node.kind === k.ExportDeclaration) &&
      specifier?.kind === k.StringLiteral &&
      /^\.\.?\/\S*$/.test(specifier.text)
    ) {
      lines.push(["import", node.pos, node.end, specifier.text]);
    }

    node.forEachChild((child) => {
      const own = pieces.get(key(child)) ?? [];
      const inner = { ...depths };
      for (const [pass, start, end] of own) {
        lines.push([pass, depths[pass] ?? 0, start, end]);
        inner[pass] = (depths[pass] ?? 0) + 1;
      }
      visit(child, inner);
    });
  };
  visit(parser.parse(file, text), {});
  const bytes = (end) => Buffer.byteLength(text.slice(0, end));
  return lines.map(([pass, ...rest]) =>
    pass === "import"
      ? `import ${bytes(rest[0])} ${bytes(rest[1])} ${rest[2]}`
      : `${pass} ${rest[0]} ${bytes(rest[1])} ${bytes(rest[2])}`,
  );
}

// Link each package separately. Tools write caches to node_modules, and a
// single link for the whole directory would let them reach the original.
// Scoped packages get their own links, so that each can be hidden. Program
// launchers in .bin are recreated, so that they start the linked packages.
//
// The packages of a workspace are links to folders of the project. Here they
// lead to the same folders of the copy. Otherwise code that was removed from
// the copy would still run. A package that the manifest takes from a folder
// outside the project is left out: nobody else could install it.
function link(from, to, project, copy) {
  const root = fs.realpathSync(project);
  let manifest = {};
  try {
    manifest = JSON.parse(fs.readFileSync(path.join(from, "..", "package.json"), "utf8"));
  } catch {
    // Without one, every package comes from a registry.
  }
  const wanted = { ...manifest.devDependencies, ...manifest.optionalDependencies, ...manifest.dependencies };
  const add = (name) => {
    const real = fs.realpathSync(path.join(from, name));
    let target = real;
    if (!real.split(path.sep).includes("node_modules")) {
      const inside = path.relative(root, real);
      if (inside !== ".." && !inside.startsWith(`..${path.sep}`) && !path.isAbsolute(inside)) {
        target = path.join(copy, inside);
      } else if (/^(workspace|file|link|portal):/.test(wanted[name])) {
        return;
      }
    }
    fs.symlinkSync(target, path.join(to, name), "junction");
  };
  fs.mkdirSync(to, { recursive: true });
  for (const name of fs.readdirSync(from)) {
    const target = path.join(from, name);
    if (!fs.statSync(target, { throwIfNoEntry: false })?.isDirectory()) continue;
    if (name === ".bin") {
      launchers(target, path.join(to, name));
    } else if (name.startsWith("@")) {
      fs.mkdirSync(path.join(to, name), { recursive: true });
      for (const child of fs.readdirSync(target)) {
        add(`${name}/${child}`);
      }
    } else if (!name.startsWith(".")) {
      add(name);
    }
  }
}

// Launchers name their package by a relative path, which now leads to the link.
function launchers(from, to) {
  fs.mkdirSync(to, { recursive: true });
  for (const name of fs.readdirSync(from)) {
    const source = path.join(from, name);
    if (fs.lstatSync(source).isSymbolicLink()) {
      fs.symlinkSync(fs.readlinkSync(source), path.join(to, name));
    } else {
      fs.copyFileSync(source, path.join(to, name));
    }
  }
}

// For each installed package: "name<TAB>uses<TAB>uses...", listing the
// installed packages it needs that Node finds at the top of node_modules.
function packages(modules) {
  const names = [];
  for (const name of fs.readdirSync(modules)) {
    if (name.startsWith(".")) continue;
    if (name.startsWith("@")) {
      for (const child of fs.readdirSync(path.join(modules, name))) names.push(`${name}/${child}`);
    } else {
      names.push(name);
    }
  }
  const real = (file) => {
    try {
      return fs.realpathSync(file);
    } catch {
      return undefined;
    }
  };
  const lines = [];
  for (const name of names) {
    const dir = real(path.join(modules, name));
    let manifest;
    try {
      manifest = JSON.parse(fs.readFileSync(path.join(dir, "package.json"), "utf8"));
    } catch {
      continue;
    }
    const wanted = Object.keys({
      ...manifest.dependencies,
      ...manifest.optionalDependencies,
      ...manifest.peerDependencies,
    });
    const uses = wanted.filter((dependency) => {
      // Node looks in node_modules beside each folder above the package.
      for (let at = dir; ; at = path.dirname(at)) {
        if (path.basename(at) !== "node_modules") {
          const found = real(path.join(at, "node_modules", dependency));
          if (found) return found === real(path.join(modules, dependency));
        }
        if (path.dirname(at) === at) return false;
      }
    });
    lines.push([name, ...uses].join("\t"));
  }
  return lines;
}

class Exit {
  constructor(code) {
    this.code = code;
  }
}

// A compiler that stays loaded between checks and reports exactly what
// `tsc` would print. Only TypeScript 5 and older offer the API it needs.
function createChecker(checkArgs) {
  const ts = require("typescript");
  if (typeof ts.emitFilesAndReportErrorsAndGetExitStatus !== "function") return undefined;
  const commandLine = ts.parseCommandLine(checkArgs);
  const directory = ts.sys.getCurrentDirectory();
  const configFile = ts.normalizePath(commandLine.options.project);
  const options = ts.convertToOptionsWithAbsolutePaths(commandLine.options, (name) =>
    ts.getNormalizedAbsolutePath(name, directory),
  );
  // Parsed files, reused while their text is unchanged. Installed packages
  // do not change during a run.
  const parsed = new Map();
  let previous;
  let installed;
  return () => {
    // Reusing the last program would also reuse how imports were resolved.
    const list = (dir) => (fs.existsSync(dir) ? fs.readdirSync(dir) : []);
    const now = [
      fs.existsSync("package.json") ? fs.readFileSync("package.json", "utf8") : "",
      ...list("node_modules").flatMap((name) =>
        name.startsWith("@") ? list(`node_modules/${name}`).map((child) => `${name}/${child}`) : [name],
      ),
    ].join("\n");
    if (now !== installed) previous = undefined;
    installed = now;
    let output = "";
    const system = {
      ...ts.sys,
      write: (text) => (output += text),
      exit: (code) => {
        throw new Exit(code);
      },
    };
    let report = ts.createDiagnosticReporter(system);
    let code;
    try {
      const config = ts.parseConfigFileWithSystem(configFile, options, new Map(), undefined, system, report);
      if (config.options.pretty) report = ts.createDiagnosticReporter(system, true);
      const host = ts.createIncrementalCompilerHost(config.options, system);
      // What tsc uses. Versions before 5.3 have no such setting.
      host.jsDocParsingMode = ts.JSDocParsingMode?.ParseForTypeErrors;
      const getSourceFile = host.getSourceFile;
      host.getSourceFile = (name, version, ...rest) => {
        const id = `${name}|${typeof version === "object" ? `${version.languageVersion}|${version.impliedNodeFormat}` : version}`;
        const known = parsed.get(id);
        if (known && name.includes("/node_modules/")) return known.file;
        const text = host.readFile(name);
        if (known && known.text === text) return known.file;
        const file = getSourceFile.call(host, name, version, ...rest);
        if (file) parsed.set(id, { text, file });
        return file;
      };
      const program = ts.createSemanticDiagnosticsBuilderProgram(
        config.fileNames,
        config.options,
        host,
        previous,
        ts.getConfigFileParsingDiagnostics(config),
        config.projectReferences,
      );
      previous = program;
      code = ts.emitFilesAndReportErrorsAndGetExitStatus(program, report, () => {}, undefined, () => {});
    } catch (error) {
      if (!(error instanceof Exit)) throw error;
      code = error.code;
    }
    return [output, code];
  };
}

// Answer requests on standard input, one JSON object per line. Each answer
// ends with a line holding a record separator and a status code.
async function serve(checkArgs) {
  let checker;
  let parser;
  const answer = (text, code) => process.stdout.write(`${text}\x1e${code}\n`);
  for await (const line of readline.createInterface({ input: process.stdin })) {
    try {
      const request = JSON.parse(line);
      if (request.task === "check") {
        checker ??= createChecker(checkArgs) ?? null;
        if (!checker) answer("", 64);
        else answer(...checker());
      } else if (request.task === "outline") {
        parser ??= await loadParser(request.config);
        answer(outline(parser, request.file).map((l) => `${l}\n`).join(""), 0);
      } else {
        answer(`Unknown task ${request.task}\n`, 65);
      }
    } catch (error) {
      answer(`${error?.stack ?? error}\n`, 70);
    }
  }
  parser?.close();
}

if (task === "link") {
  link(root, ...args);
} else if (task === "packages") {
  console.log(packages(root).join("\n"));
} else if (task === "configs") {
  console.log(configs(args[0]).join("\n"));
} else if (task === "serve") {
  await serve(args);
} else {
  const [file, config] = args;
  const parser = await loadParser(config);
  try {
    const lines = outline(parser, file);
    if (lines.length > 0) console.log(lines.join("\n"));
  } finally {
    parser.close();
  }
}
