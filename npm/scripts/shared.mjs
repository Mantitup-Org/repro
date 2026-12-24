// Facts the release scripts share. The version comes from Cargo.toml, so
// the npm packages always match the Rust crate.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const mainDir = join(root, "npm", "repro");

/** Every platform Repro is built for, from npm/repro/platforms.json. */
export const platforms = JSON.parse(readFileSync(join(mainDir, "platforms.json"), "utf8"));

export const mainPackage = JSON.parse(readFileSync(join(mainDir, "package.json"), "utf8"));

/** The version in the [package] section of Cargo.toml. */
export function crateVersion() {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const section = cargo.split(/^\[/m).find((part) => part.startsWith("package]"));
  const match = section?.match(/^version\s*=\s*"([^"]+)"/m);
  if (!match) throw new Error("Cargo.toml has no version in its [package] section");
  return match[1];
}

/** For example @mantitup/repro-linux-x64. */
export function packageName(platform) {
  return `${mainPackage.name}-${platform.os}-${platform.cpu}`;
}

/** The name of the built program on that platform. */
export function binaryName(platform) {
  return platform.os === "win32" ? "repro.exe" : "repro";
}

/** The folder name CI uses for a platform's build, such as repro-linux-x64. */
export function artifactName(platform) {
  return `repro-${platform.os}-${platform.cpu}`;
}

/** Starts the program if it can run here, and checks its version. Returns whether it could. */
export function checkVersion(platform, binary) {
  if (platform.os !== process.platform || platform.cpu !== process.arch) return false;
  const expected = `repro ${crateVersion()}`;
  const output = execFileSync(binary, ["--version"], { encoding: "utf8" }).trim();
  if (output !== expected) throw new Error(`${binary} reports "${output}" instead of "${expected}"`);
  return true;
}

/** Reads --name value and --flag arguments. */
export function parseArgs(argv, flags = []) {
  const options = { _: [] };
  for (let index = 0; index < argv.length; index++) {
    const arg = argv[index];
    if (!arg.startsWith("--")) {
      options._.push(arg);
    } else if (flags.includes(arg.slice(2))) {
      options[arg.slice(2)] = true;
    } else {
      const value = argv[++index];
      if (value === undefined) throw new Error(`${arg} needs a value`);
      options[arg.slice(2)] = value;
    }
  }
  return options;
}
