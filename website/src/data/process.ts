import type { ProcessCheck, ProcessFile, ProcessResult, ProcessStep } from "@/types/process";
import type { SectionCopy } from "@/types/copy";

/**
 * The pinned "How it works" section on the home page. It replays the
 * storefront example: 13 files and 240 lines down to 1 file and 30 lines.
 */
export const processSteps: ProcessStep[] = [
  {
    title: "Capture the failure",
    line: "Capture",
    body: "Repro runs the check twice on a copy. Both runs must report the same error before it removes any code.",
  },
  {
    title: "Trim the project",
    line: "Reduce",
    body: "Repro tries removing files, statements and JSX. It also replaces function bodies with stubs and merges files.",
  },
  {
    title: "Check every candidate",
    line: "Check",
    body: "A change stays only if the same failure appears. A new error, or no error at all, undoes it.",
  },
  {
    title: "Verify and export",
    line: "Export",
    body: "Repro trims dependencies and runs the result twice in a clean folder. Both runs must reproduce the original error.",
  },
];

/** The storefront's source files with their line counts, in the order they disappear. */
export const processFiles: ProcessFile[] = [
  { path: "src/components/Filters.tsx", lines: 20 },
  { path: "src/hooks/useProducts.ts", lines: 23 },
  { path: "src/components/ProductList.tsx", lines: 17 },
  { path: "src/components/ProductCard.tsx", lines: 20 },
  { path: "src/components/Header.tsx", lines: 15 },
  { path: "src/lib/catalog.ts", lines: 13 },
  { path: "src/App.tsx", lines: 25 },
  { path: "src/main.tsx", lines: 10 },
  { path: "src/hooks/useCart.ts", lines: 27 },
  { path: "src/types.ts", lines: 14 },
  { path: "src/components/Price.tsx", lines: 14 },
  { path: "src/lib/money.ts", lines: 11 },
  { path: "src/components/CartSummary.tsx", lines: 31, failing: true },
];

export const processError = "TS2322: Type 'string' is not assignable to type 'number'.";

/** How Repro decides about each candidate. Each outcome follows its rules. */
export const processChecks: ProcessCheck[] = [
  { change: "Remove Filters.tsx", result: "same error", kept: true },
  { change: "Stub the body of formatMoney", result: "same error", kept: true },
  { change: "Remove <Price> from the cart", result: "error gone", kept: false },
  { change: "Remove the cents attribute", result: "new error", kept: false },
  { change: "Merge money.ts into CartSummary.tsx", result: "same error", kept: true },
];

export const processResult: ProcessResult = {
  folder: "storefront-repro/",
  file: "src/components/CartSummary.tsx",
  lines: 30,
  removed: ["react", "react-dom", "vite", "@types/react", "@types/node"],
};

const totalLines = processFiles.reduce((total, file) => total + file.lines, 0);

export const processSection = {
  eyebrow: "How it works",
  title: "Remove, check, repeat.",
  intro: `Rewriting a bug from scratch can change the error. Watch Repro shrink the original storefront from ${totalLines} lines to ${processResult.lines} and keep the same TypeScript error.`,
  more: "Why start with the original code?",
  steps: "Reduction steps",
  meters: { files: "Files", lines: "Lines", total: "/ {total}" },
  keepScrolling: "Scroll or select a step",
  project: "storefront/",
  states: { files: "source files", checks: "checking", result: "exported" },
  run: "Run {run}",
  agree: "Same error",
  error: "TS2322",
  target: "Target",
  kept: "kept",
  undone: "undone",
  result: {
    file: "{lines} lines · the same TS2322 error",
    packages: "package.json and the lockfile",
    removed: "Removed {packages}",
    readme: "README.md",
    readmeDetail: "The commands, the expected error and the tool versions",
    verified: "Verified twice in a clean folder",
  },
} satisfies SectionCopy & Record<string, unknown>;
