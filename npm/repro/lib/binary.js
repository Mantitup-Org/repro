"use strict";

// Finds the Repro program for this computer. Each platform's program is in
// its own package, such as @mantitup/repro-linux-x64; npm installs only the
// one whose "os" and "cpu" match.

const path = require("node:path");

const platforms = require("../platforms.json");
const { name: mainPackage } = require("../package.json");

/** The package that holds the program for a platform. */
function packageFor(os, cpu) {
  return `${mainPackage}-${os}-${cpu}`;
}

/** The path of the Repro program, or an Error that says what to do. */
function findBinary() {
  // For testing a local build: REPRO_BINARY=target/release/repro npx repro
  if (process.env.REPRO_BINARY) return process.env.REPRO_BINARY;

  const { platform, arch } = process;
  const file = platform === "win32" ? "repro.exe" : "repro";

  if (!platforms.some((item) => item.os === platform && item.cpu === arch)) {
    const supported = platforms.map((item) => `${item.os} ${item.cpu}`).join(", ");
    return new Error(
      `Repro has no build for ${platform} ${arch}. Builds exist for ${supported}.\n` +
        "You can build it from source with Rust: https://github.com/Mantitup-Org/repro",
    );
  }

  const name = packageFor(platform, arch);
  try {
    const manifest = require.resolve(`${name}/package.json`);
    return path.join(path.dirname(manifest), "bin", file);
  } catch {
    return new Error(
      `The package ${name}, which holds Repro for this computer, is not installed.\n` +
        "It is an optional dependency: install again without --no-optional or --omit=optional.",
    );
  }
}

module.exports = { findBinary, packageFor };
