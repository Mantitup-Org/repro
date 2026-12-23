// Builds the npm packages, ready to publish, from Repro programs that are
// already built.
//
//   node npm/scripts/stage.mjs --artifacts <folder> [--out npm/dist] [--allow-missing]
//
// <folder> holds one folder per platform, named as artifactName() says, with
// the program inside: artifacts/repro-linux-x64/repro. The output has one
// folder per package. --allow-missing skips platforms without a program, for
// trying the packages locally; a release needs every platform.

import { execFileSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";

import {
  artifactName,
  binaryName,
  crateVersion,
  mainDir,
  mainPackage,
  packageName,
  parseArgs,
  platforms,
  root,
} from "./shared.mjs";

const MARKER = ".repro-npm-stage";
const LICENSES = ["LICENSE", "NOTICE"];

const options = parseArgs(process.argv.slice(2), ["allow-missing"]);
if (!options.artifacts) {
  console.error("Usage: node npm/scripts/stage.mjs --artifacts <folder> [--out <folder>] [--allow-missing]");
  process.exit(1);
}
const artifacts = resolve(options.artifacts);
const out = resolve(options.out ?? join(root, "npm", "dist"));
const version = crateVersion();

prepareOutput(out);

const staged = [];
for (const platform of platforms) {
  const binary = join(artifacts, artifactName(platform), binaryName(platform));
  if (!existsSync(binary)) {
    if (options["allow-missing"]) {
      console.log(`skip   ${packageName(platform)} (no program at ${binary})`);
      continue;
    }
    console.error(`No program for ${platform.os} ${platform.cpu} at ${binary}`);
    process.exit(1);
  }
  // Check the staged copy: the artifact is not executable until it is staged.
  checkVersion(platform, stagePlatform(platform, binary));
  staged.push(platform);
}
if (staged.length === 0) {
  console.error(`No programs found in ${artifacts}`);
  process.exit(1);
}
stageMain(staged);
console.log(`\nPackages for ${version} are in ${out}`);

/** Starts from an empty folder, only ever deleting one this script made. */
function prepareOutput(folder) {
  if (existsSync(folder) && readdirSync(folder).length > 0) {
    if (!existsSync(join(folder, MARKER))) {
      console.error(`${folder} is not empty and was not made by this script. Choose another --out.`);
      process.exit(1);
    }
    rmSync(folder, { recursive: true });
  }
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, MARKER), "Made by npm/scripts/stage.mjs. Safe to delete.\n");
}

/** Runs the program when it can run here, and checks it reports this version. */
function checkVersion(platform, binary) {
  if (platform.os !== process.platform || platform.cpu !== process.arch) return;
  const output = execFileSync(binary, ["--version"], { encoding: "utf8" }).trim();
  if (output !== `repro ${version}`) {
    console.error(`${binary} reports "${output}", but Cargo.toml says ${version}`);
    process.exit(1);
  }
}

/** Makes the package for one platform and returns the path of its program. */
function stagePlatform(platform, binary) {
  const name = packageName(platform);
  const dir = join(out, name.replace("/", "__"));
  mkdirSync(join(dir, "bin"), { recursive: true });

  const target = join(dir, "bin", binaryName(platform));
  copyFileSync(binary, target);
  // Build artifacts lose the executable bit on the way from CI.
  chmodSync(target, 0o755);

  writeJson(join(dir, "package.json"), {
    name,
    version,
    description: `The Repro program for ${platform.os} ${platform.cpu}. Install ${mainPackage.name} instead.`,
    license: mainPackage.license,
    repository: mainPackage.repository,
    os: [platform.os],
    cpu: [platform.cpu],
    files: ["bin", ...LICENSES],
    preferUnplugged: true,
  });
  copyLicenses(dir);
  console.log(`staged ${name}`);
  return target;
}

function stageMain(included) {
  const dir = join(out, mainPackage.name.replace("/", "__"));
  for (const entry of mainPackage.files) {
    cpSync(join(mainDir, entry), join(dir, entry), { recursive: true });
  }
  // npm always packs README.md and shows it on the package's page.
  copyFileSync(join(mainDir, "README.md"), join(dir, "README.md"));
  writeJson(join(dir, "package.json"), {
    ...mainPackage,
    version,
    // npm adds LICENSE by itself but not NOTICE, so both are listed.
    files: [...mainPackage.files, ...LICENSES],
    optionalDependencies: Object.fromEntries(included.map((platform) => [packageName(platform), version])),
  });
  chmodSync(join(dir, "bin", "repro.js"), 0o755);
  copyLicenses(dir);
  console.log(`staged ${mainPackage.name}`);
}

function copyLicenses(dir) {
  for (const license of LICENSES) copyFileSync(join(root, license), join(dir, license));
}

function writeJson(file, value) {
  writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);
}
