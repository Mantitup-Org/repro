// Prints the version and the build matrix for the release workflow, and
// checks that a release tag matches the version in Cargo.toml.
//
//   node npm/scripts/plan.mjs
//
// In GitHub Actions the values go to $GITHUB_OUTPUT as `version` and `matrix`.

import { appendFileSync } from "node:fs";

import { crateVersion, platforms } from "./shared.mjs";

const version = crateVersion();

if (process.env.GITHUB_REF_TYPE === "tag") {
  const tag = process.env.GITHUB_REF_NAME;
  if (tag !== `v${version}`) {
    console.error(`The tag ${tag} does not match the version in Cargo.toml, ${version}. Tag v${version} instead.`);
    process.exit(1);
  }
}

// One job per kind of machine: build.mjs builds all of its platforms.
const matrix = [...new Set(platforms.map((platform) => platform.runner))].map((runner) => {
  const builds = platforms.filter((platform) => platform.runner === runner);
  return {
    runner,
    name: builds.map((platform) => `${platform.os}-${platform.cpu}`).join(" + "),
    targets: builds.map((platform) => platform.target).join(","),
  };
});
const lines = [`version=${version}`, `matrix=${JSON.stringify(matrix)}`];

if (process.env.GITHUB_OUTPUT) {
  appendFileSync(process.env.GITHUB_OUTPUT, `${lines.join("\n")}\n`);
}
console.log(lines.join("\n"));
