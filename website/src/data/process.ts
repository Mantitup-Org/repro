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
    body: "Repro tries removing files and statements. It also replaces function bodies with stubs and merges files.",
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

export const storefront = { processFiles, processResult, processChecks, processError, processSection };

export const bookings: typeof storefront = {
  processFiles: [
    { path: "tests/test_money.py", lines: 9 },
    { path: "tests/test_prices.py", lines: 22 },
    { path: "tests/conftest.py", lines: 15 },
    { path: "bookings/__init__.py", lines: 1 },
    { path: "bookings/data.py", lines: 13 },
    { path: "bookings/money.py", lines: 13 },
    { path: "bookings/models.py", lines: 31 },
    { path: "bookings/report.py", lines: 13 },
    { path: "bookings/vouchers.py", lines: 14 },
    { path: "bookings/prices.py", lines: 26, failing: true },
    { path: "main.py", lines: 15 },
  ],
  processResult: {
    folder: "bookings-repro/",
    file: "main.py",
    lines: 54,
    removed: ["pytest", "requests"],
  },
  processChecks: [
    { change: "Remove the tests", result: "same error", kept: true },
    { change: "Remove the voucher code", result: "error gone", kept: false },
    { change: "Remove the call to total()", result: "error gone", kept: false },
    { change: "Empty the voucher list", result: "same error", kept: true },
    { change: "Merge the modules into main.py", result: "same error", kept: true },
  ],
  processError: "AttributeError: 'NoneType' object has no attribute 'percent'",
  processSection: {
    ...processSection,
    intro: "Watch Repro shrink a Python booking app from 172 lines to 54 while keeping the same exception in total().",
    project: "bookings/",
    error: "AttributeError",
    result: {
      ...processSection.result,
      file: "{lines} lines · the same AttributeError",
      packages: "requirements.txt",
    },
  },
};
