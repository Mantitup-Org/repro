// Keep Vitest loaded in one copy of a project and run one test on request.
//
// Arguments: the report path, the test file and the name pattern, which may
// be empty. Each request line runs the test once and writes Vitest's JSON
// report. Each answer ends with a line holding a record separator and a
// status code: 0 after a run, 64 if this Vitest cannot be kept loaded.

import readline from "node:readline";

const [report, file, pattern] = process.argv.slice(1);
const answer = (text, code) => process.stdout.write(`${text}\x1e${code}\n`);
const slash = (path) => path.replaceAll("\\", "/");

let vitest;

async function start() {
  const { createVitest } = await import("vitest/node");
  const created = await createVitest("test", {
    root: process.cwd(),
    watch: false,
    reporters: ["json"],
    outputFile: report,
    ...(pattern ? { testNamePattern: new RegExp(pattern) } : {}),
  });
  if (typeof created.invalidateFile !== "function" || !created.projects) {
    await created.close();
    return null;
  }
  return created;
}

// Forget every module Vitest read from the project, since any may have
// changed or been removed.
function forgetModules() {
  const root = slash(process.cwd());
  for (const { vite } of vitest.projects) {
    for (const environment of Object.values(vite.environments ?? {})) {
      for (const module of environment.moduleGraph.idToModuleMap.values()) {
        if (module.file && slash(module.file).startsWith(root) && !module.file.includes("node_modules")) {
          vitest.invalidateFile(slash(module.file));
        }
      }
    }
  }
}

for await (const line of readline.createInterface({ input: process.stdin })) {
  try {
    vitest ??= (await start()) ?? false;
    if (!vitest) {
      answer("", 64);
      continue;
    }
    forgetModules();
    await vitest.start([file]);
    process.exitCode = 0;
    answer("", 0);
  } catch (error) {
    answer(`${error?.stack ?? error}\n`, 70);
  }
}
await vitest?.close?.();
