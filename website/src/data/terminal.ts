import type { TerminalLine } from "@/types/terminal";

/**
 * Output of `repro scan examples/gallery --all`, shortened. Copied from a
 * real run, so update it when the output changes.
 */
export const scanOutput: TerminalLine[] = [
  { tone: "strong", text: "$ repro scan examples/gallery --all" },
  { tone: "ok", text: "✓ TypeScript · tsconfig.json · 1 error" },
  { tone: "ok", text: "✓ npm run build · 1 error" },
  { tone: "plain", text: "" },
  { tone: "strong", text: "2 failures found" },
  { tone: "plain", text: "   1. [TypeScript]     src/card.ts(1,10): error TS2724: '\"./dates\"' has no exported member named 'formatDate'." },
  { tone: "plain", text: '   2. [npm run build]  [MISSING_EXPORT] "formatDate" is not exported by "src/dates.ts"' },
  { tone: "plain", text: "" },
  { tone: "accent", text: "◆ Keeping TS2724 in src/card.ts" },
  { tone: "ok", text: "✓ 4 jobs · compiler kept loaded · each round confirmed by tsc" },
  { tone: "ok", text: "✓ Searched 30 candidates in 4.4 s" },
  { tone: "ok", text: "✓ Removed 2 dependencies from package.json" },
  { tone: "ok", text: "✓ Replayed twice in a clean folder" },
  { tone: "plain", text: "" },
  { tone: "muted", text: "Before  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━     6 files     59 lines" },
  { tone: "accent", text: "After   ━─────────────────────────────     2 files      2 lines   -96.6% lines" },
  { tone: "plain", text: "" },
  { tone: "error", text: "× src/card.ts(1,10): error TS2724" },
  { tone: "muted", text: "  gallery-repro/1-ts2724" },
];

export const scanCaption = "repro scan · examples/gallery";
