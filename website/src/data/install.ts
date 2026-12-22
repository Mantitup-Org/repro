import { site } from "@/config/site";
import type { InstallMethod } from "@/types/install";

/** Ways to install Repro, in the order the install page shows them. */
export const installMethods: InstallMethod[] = [
  {
    id: "cargo",
    title: "Cargo",
    description: "Builds the latest version from GitHub. Needs Rust 1.85 or later.",
    available: true,
    commands: [`cargo install --git ${site.repository} --locked`],
  },
  {
    id: "source",
    title: "From source",
    description: "Clone the repository and build it yourself.",
    available: true,
    commands: [
      `git clone ${site.repository}.git`,
      "cd repro",
      "cargo build --release",
      "./target/release/repro --help",
    ],
  },
  {
    id: "npm",
    title: "npm",
    description:
      "Run Repro without Rust, through npx or a global install. The npm package is not published yet.",
    available: false,
    commands: ["npx @mantitup/repro scan .", "npm install --global @mantitup/repro"],
  },
];

/** What every install needs. */
export const requirements: string[] = [
  "Node.js on your path. Tested with Node.js 24",
  "Rust 1.85 or later with Cargo, to build Repro",
  "The project's own dependencies, already installed",
];
