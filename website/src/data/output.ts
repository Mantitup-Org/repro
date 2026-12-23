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
    problem: {
      line: 1,
      column: 10,
      length: 10,
      code: "TS2724",
      message: "'\"./dates\"' has no exported member named 'formatDate'. Did you mean 'formatDay'?",
    },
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
    removed: [
      { after: 10, text: "    \"nanoid\": \"5.1.6\"" },
      { after: 12, text: "    \"vite\": \"8.4.5\"" },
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
    title: "Only the code that still fails",
    body: "The remaining source with your original configuration, still failing with the same error. `card.ts` went from 12 lines to 1.",
    file: "src/card.ts",
    highlight: [1],
  },
  {
    title: "Only the packages it needs",
    body: "`package.json` and the lockfile stay. `nanoid` and `vite` are gone, because the error does not need them.",
    file: "package.json",
    highlight: [10],
  },
  {
    title: "Instructions that travel with it",
    body: "A README with the commands to run, the expected failure and the tool versions.",
    file: "README.md",
    highlight: [6, 7, 13, 18],
  },
  {
    title: "Checked before you see it",
    body: "Repro replays the folder twice in a clean directory. If that fails, the README says `UNVERIFIED`.",
    file: "README.md",
    highlight: [20],
  },
];

export const outputSection = {
  eyebrow: "What you get",
  title: "A folder you can attach to an issue.",
  intro:
    "Your project is never changed. Repro writes a new folder for each failure, ready to zip or push. These are the files it wrote for the gallery example.",
  treeLabel: "Files in the reproduction",
  sourceFolder: "src/",
  otherFiles: "{files} files",
  removed: "Removed:",
  problem: "Error:",
  verified: "Verified twice",
  note: "`examples/gallery` was read, never written.",
} satisfies SectionCopy & Record<string, string>;
