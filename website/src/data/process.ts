import type { ProcessCheck, ProcessFile, ProcessResult, ProcessStep } from "@/types/process";
import type { SectionCopy } from "@/types/copy";

/**
 * The pinned "How it works" section on the home page. It replays the
 * storefront example: 13 files and 240 lines down to 1 file and 30 lines.
 */
export const processSteps: ProcessStep[] = [
  {
    title: "Capture the failure",
    line: "Two runs, the same error",
    body: "The check runs twice on a copy of your project. Both runs must report the same error before anything is removed.",
  },
  {
    title: "Propose something smaller",
    line: "Remove, stub and merge",
    body: "Starting at the file that fails, Repro removes files, statements and JSX, and replaces function bodies with stubs.",
  },
  {
    title: "Check every candidate",
    line: "Keep only what still fails",
    body: "A change stays only if the same failure appears. A new error, or no error at all, undoes it.",
  },
  {
    title: "Verify and export",
    line: "Replay twice, then save",
    body: "Unused dependencies go, the result is replayed in a clean folder, and a README explains how to run it.",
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
  intro: `Repro shrinks a copy of your project one change at a time, and keeps a change only when the bug survives it. Scroll to watch the storefront example go from ${totalLines} lines to ${processResult.lines}.`,
  step: "Step {step} of {total}",
  meters: { files: "Files", lines: "Lines", total: "/ {total}" },
  keepScrolling: "Keep scrolling",
  project: "storefront/",
  states: { files: "copy of your project", checks: "checking", result: "exported" },
  run: "Run {run} · TS2322",
  agree: "Runs agree",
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
    verified: "Verified · replayed twice in a clean folder",
  },
} satisfies SectionCopy & Record<string, unknown>;
