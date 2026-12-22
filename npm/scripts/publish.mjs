// Publishes the packages stage.mjs made: every platform package first, then
// the main package, so the main package never points at a missing one.
// Versions already on npm are skipped, so a failed release can run again.
//
//   node npm/scripts/publish.mjs [--dir npm/dist] [--tag latest] [--dry-run]

import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { mainPackage, packageName, parseArgs, platforms, root } from "./shared.mjs";

const options = parseArgs(process.argv.slice(2), ["dry-run"]);
const dir = resolve(options.dir ?? join(root, "npm", "dist"));
const tag = options.tag ?? "latest";
const dryRun = Boolean(options["dry-run"]);

const order = [...platforms.map(packageName), mainPackage.name];
for (const name of order) {
  const folder = join(dir, name.replace("/", "__"));
  if (!existsSync(folder)) {
    if (name === mainPackage.name) fail(`${folder} is missing. Run stage.mjs first.`);
    console.log(`skip    ${name} (not staged)`);
    continue;
  }
  const { version } = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
  if (isPublished(name, version)) {
    console.log(`skip    ${name}@${version} (already on npm)`);
    continue;
  }
  const args = ["publish", "--access", "public", "--tag", tag];
  // Provenance links the package to the workflow run that built it.
  if (process.env.GITHUB_ACTIONS === "true") args.push("--provenance");
  if (dryRun) args.push("--dry-run");
  console.log(`publish ${name}@${version}${dryRun ? " (dry run)" : ""}`);
  run(args, folder);
}

function isPublished(name, version) {
  try {
    const found = execSync(`npm view ${name}@${version} version`, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    return found === version;
  } catch {
    // npm view fails with E404 for a package or version that does not exist yet.
    return false;
  }
}

// npm is npm.cmd on Windows, which only runs through a shell, so npm runs as
// one command line. It holds only package names, versions and fixed flags;
// the package folder is the working directory, never part of the command.
function run(args, cwd) {
  execSync(`npm ${args.join(" ")}`, { cwd, stdio: "inherit" });
}

function fail(message) {
  console.error(message);
  process.exit(1);
}
