// Builds Repro for every platform that one kind of CI machine handles, so a
// release needs only one machine of each kind.
//
//   node npm/scripts/build.mjs --runner macos-latest [--out dist]
//
// The output has one folder per platform, as stage.mjs expects:
// dist/repro-darwin-x64/repro. A program that can run here is also started
// once, to check its version.

import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

import { artifactName, binaryName, checkVersion, parseArgs, platforms, root } from "./shared.mjs";

const options = parseArgs(process.argv.slice(2));
const builds = platforms.filter((platform) => platform.runner === options.runner);
if (builds.length === 0) {
  const runners = [...new Set(platforms.map((platform) => platform.runner))];
  console.error(`Usage: node npm/scripts/build.mjs --runner <${runners.join("|")}> [--out <folder>]`);
  process.exit(1);
}
const out = resolve(options.out ?? join(root, "dist"));

for (const platform of builds) {
  console.log(`\nBuilding ${platform.os} ${platform.cpu}`);
  execFileSync("cargo", ["build", "--release", "--locked", "--target", platform.target], {
    cwd: root,
    stdio: "inherit",
  });
  const folder = join(out, artifactName(platform));
  const binary = join(folder, binaryName(platform));
  mkdirSync(folder, { recursive: true });
  copyFileSync(join(root, "target", platform.target, "release", binaryName(platform)), binary);
  const checked = checkVersion(platform, binary);
  console.log(`${binary} (${checked ? "version checked" : "cannot run here"})`);
}
