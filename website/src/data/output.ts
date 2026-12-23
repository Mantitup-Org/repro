// The files `repro scan examples/gallery --all` wrote for the TypeScript error,
// copied from a real run. Regenerate them from a new run if the export changes.

import type { SectionCopy } from "@/types/copy";
import type { OutputFile, OutputFolder, OutputPoint } from "@/types/output";

export const outputFolder: OutputFolder = { root: "gallery-repro", name: "1-ts2724", other: { name: "2-build", files: 8 } };

export const outputFiles: OutputFile[] = [
  {
    path: "README.md",
    lines: [
      "# Reproduction of TS2724",
      "",
      "Run these commands in this folder.",
      "",
      "```sh",
      "npm ci --ignore-scripts",
      "npx tsc --noEmit --pretty false --noUnusedLocals false --noUnusedParameters false -p tsconfig.json",
      "```",
      "",
      "Expected failure:",
      "",
      "```text",
      "src/card.ts(1,10): error TS2724: '\"./dates\"' has no exported member named 'formatDate'. Did you mean 'formatDay'?",
      "```",
      "",
      "These dependencies were removed from `package.json` because the failure does not need them: nanoid, vite.",
      "",
      "Found with TypeScript 5.9.3 and Node.js 24.22.1.",
      "",
      "**Status** · Verified twice in a clean directory with the original project's installed packages. A fresh install was not tested."
    ],
  },
  {
    path: "src/card.ts",
    before: 12,
    lines: [
      "import { formatDate } from \"./dates\";"
    ],
  },
  {
    path: "src/dates.ts",
    before: 10,
    lines: [
      "export function formatDay(): string { throw 0; }"
    ],
  },
  {
    path: "package.json",
    before: 17,
    lines: [
      "{",
      "  \"name\": \"repro-example-gallery\",",
      "  \"version\": \"1.0.0\",",
      "  \"private\": true,",
      "  \"type\": \"module\",",
      "  \"scripts\": {",
      "    \"dev\": \"vite\",",
      "    \"build\": \"vite build\"",
      "  },",
      "  \"dependencies\": {},",
      "  \"devDependencies\": {",
      "    \"typescript\": \"5.9.3\"",
      "  }",
      "}"
    ],
  },
  {
    path: "package-lock.json",
    lines: [
      "{",
      "  \"name\": \"repro-example-gallery\",",
      "  \"version\": \"1.0.0\",",
      "  \"lockfileVersion\": 3,",
      "  \"requires\": true,",
      "  \"packages\": {",
      "    \"\": {",
      "      \"name\": \"repro-example-gallery\",",
      "      \"version\": \"1.0.0\",",
      "      \"dependencies\": {},",
      "      \"devDependencies\": {",
      "        \"typescript\": \"5.9.3\"",
      "      }",
      "    },",
      "    \"node_modules/typescript\": {",
      "      \"version\": \"5.9.3\",",
      "      \"resolved\": \"https://registry.npmjs.org/typescript/-/typescript-5.9.3.tgz\",",
      "      \"integrity\": \"sha512-jl1vZzPDinLr9eUt3J/t7V6FgNEw9QjvBPdysz9KfQDD41fQrC2Y4vKQdiaUpFT4bXlb1RHhLpp8wtm6M5TgSw==\",",
      "      \"dev\": true,",
      "      \"license\": \"Apache-2.0\",",
      "      \"bin\": {",
      "        \"tsc\": \"bin/tsc\",",
      "        \"tsserver\": \"bin/tsserver\"",
      "      },",
      "      \"engines\": {",
      "        \"node\": \">=14.17\"",
      "      }",
      "    }",
      "  }",
      "}"
    ],
  },
  {
    path: "tsconfig.json",
    lines: [
      "{",
      "  \"compilerOptions\": {",
      "    \"target\": \"ES2022\",",
      "    \"module\": \"ESNext\",",
      "    \"moduleResolution\": \"Bundler\",",
      "    \"strict\": true,",
      "    \"noEmit\": true,",
      "    \"skipLibCheck\": true,",
      "    \"lib\": [\"ES2022\", \"DOM\"]",
      "  },",
      "  \"include\": [\"src\"]",
      "}"
    ],
  },
];

export const outputPoints: OutputPoint[] = [
  {
    title: "The failing import",
    body: "card.ts asks for formatDate. The other file exports formatDay.",
    file: "src/card.ts",
    highlight: [1],
  },
  {
    title: "Package manifest",
    body: "Only TypeScript remains in devDependencies. The lockfile pins its version.",
    file: "package.json",
    highlight: [10, 12],
  },
  {
    title: "Replay commands",
    body: "The README shows how to install packages, run the compiler and spot the error.",
    file: "README.md",
    highlight: [6, 7, 13, 18],
  },
  {
    title: "Verification status",
    body: "The error appeared twice with the original packages. A fresh install wasn’t tested.",
    file: "README.md",
    highlight: [20],
  },
];

export const outputSection = {
  eyebrow: "What you get",
  title: "A folder you can attach to an issue.",
  intro:
    "One scan of the gallery project found two failures. Explore the six files that reproduce the TypeScript error.",
  browse: "Choose any file to inspect the exported project.",
  files: "Browse files",
  close: "Hide files",
  diagnostic: "TS2724 · No export named ‘formatDate’",
  seeExport: "See the export in dates.ts",
  seeImport: "See the import in card.ts",
  treeLabel: "Files in the reproduction",
  sourceFolder: "src/",
  otherFiles: "{files} files",
  note: "Read-only preview of `gallery-repro/1-ts2724`.",
} satisfies SectionCopy & Record<string, string>;
