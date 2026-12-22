import { reduction } from "@/lib/format";
import type { SectionCopy } from "@/types/copy";
import type { ExampleResult } from "@/types/examples";
import { exampleResults } from "./examples";

const sum = (pick: (result: ExampleResult) => number) =>
  exampleResults.reduce((total, result) => total + pick(result), 0);

/** The examples added up. */
export const totals = {
  linesBefore: sum((result) => result.before.lines),
  linesAfter: sum((result) => result.after.lines),
  filesBefore: sum((result) => result.before.files),
  filesAfter: sum((result) => result.after.files),
  removed: sum((result) => result.removed.length),
  fastest: Math.min(...exampleResults.map((result) => result.seconds)),
  slowest: Math.max(...exampleResults.map((result) => result.seconds)),
};

/** The four numbers above the chart. */
export const resultStats = [
  {
    label: "Fewer lines",
    value: `${reduction(totals.linesBefore, totals.linesAfter)}%`,
    detail: `${totals.linesBefore} → ${totals.linesAfter} lines across ${exampleResults.length} examples`,
  },
  {
    label: "Files left",
    value: `${totals.filesBefore} → ${totals.filesAfter}`,
    detail: "Most bugs end in a single file",
  },
  {
    label: "Dependencies removed",
    value: String(totals.removed),
    detail: "Taken out of package.json when the bug did not need them",
  },
  {
    label: "Time per bug",
    value: `${totals.fastest}–${totals.slowest} s`,
    detail: "Builds and tests take longest, because every check runs them",
  },
];

export const resultsSection = {
  eyebrow: "Results",
  title: "Measured on real projects.",
  intro:
    "Every example ships in the repository with one bug. These are the numbers from running Repro on them, on Windows with Node.js 24.",
  panelTitle: "Lines of code, before and after",
  viewsLabel: "Show as",
  views: { chart: "Chart", table: "Table" },
  rowLabel: "{name}: {before} lines before, {after} after, {time}",
  reduced: "−{percent}%",
  left: "{lines} lines left",
  axis: "lines",
  folder: "examples/{name}",
  removed: "{dependencies} removed",
  table: {
    example: "Example",
    before: "Before",
    after: "After",
    reduced: "Fewer lines",
    time: "Time",
    removed: "Removed from package.json",
  },
  footnote: "Times are wall-clock, rounded, for the whole reduction.",
  examplesLink: "Try the examples",
} satisfies SectionCopy & Record<string, unknown>;
