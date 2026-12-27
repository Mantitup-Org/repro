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

// Shortened from the bookings reduction with Repro 0.7.1 on Python 3.11.9.
export const bookingOutput: TerminalLine[] = [
  { tone: "strong", text: '$ repro reduce examples/bookings --run "python main.py" --out ../bookings-repro' },
  { tone: "ok", text: "✓ Python 3.11.9" },
  { tone: "ok", text: "✓ 11 source files · 172 lines · 1 configuration file" },
  { tone: "ok", text: "✓ Two runs agree · 1 error" },
  { tone: "plain", text: "" },
  { tone: "accent", text: "◆ Keeping AttributeError: 'NoneType' object has no attribute 'percent'" },
  { tone: "ok", text: "✓ 4 jobs · every candidate checked by running it" },
  { tone: "ok", text: "✓ Searched 411 candidates in 57.6 s" },
  { tone: "ok", text: "✓ Removed 2 dependencies from requirements.txt" },
  { tone: "ok", text: "✓ Replayed twice in a clean folder" },
  { tone: "plain", text: "" },
  { tone: "muted", text: "Before  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━    11 files    172 lines" },
  { tone: "accent", text: "After   ━━━━━━━━━─────────────────────      1 file     54 lines   -68.6% lines" },
  { tone: "plain", text: "" },
  { tone: "error", text: "× AttributeError: 'NoneType' object has no attribute 'percent'" },
  { tone: "plain", text: '      File "main.py", line 38, in total' },
  { tone: "muted", text: "  bookings-repro/" },
];

export const scanCaption = "repro scan · examples/gallery";
