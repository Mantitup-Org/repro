import type { InstallMethod } from "@/types/install";

/** Ways to install Repro, in the order the install page shows them. */
export const installMethods: InstallMethod[] = [
  {
    id: "npx",
    title: "Run it once",
    description: "Try Repro on the project in this folder, without installing anything.",
    commands: ["npx @mantitup/repro scan ."],
  },
  {
    id: "npm",
    title: "Install the command",
    description: "Puts repro on your path, so you can use it in any project.",
    commands: ["npm install --global @mantitup/repro", "repro scan ."],
  },
];

/** What every install needs. */
export const requirements: string[] = [
  "Node.js 18 or later",
  "Windows, macOS or Linux, on x64 or arm64",
  "The project's own dependencies, already installed",
];
