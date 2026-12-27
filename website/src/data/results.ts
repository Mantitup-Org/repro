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

export const resultStats = [
  {
    id: "lines",
    label: "Fewer lines",
    value: `${reduction(totals.linesBefore, totals.linesAfter)}%`,
    detail: `${totals.linesBefore} → ${totals.linesAfter} lines of code`,
  },
  {
    id: "files",
    label: "Files remaining",
    value: `${totals.filesBefore} → ${totals.filesAfter}`,
    detail: `${exampleResults.filter((result) => result.after.files === 1).length} of ${exampleResults.length} reduced to one file`,
  },
  {
    id: "packages",
    label: "Dependencies removed",
    value: String(totals.removed),
    detail: `Across ${exampleResults.filter((result) => result.removed.length).length} projects`,
  },
  {
    id: "time",
    label: "Time per bug",
    value: `${totals.fastest}–${totals.slowest} s`,
    detail: "The build took longest",
  },
] as const;

export const resultsSection = {
  eyebrow: "Results",
  title: "Measured on real projects.",
  intro:
    `We ran all ${exampleResults.length} examples on Windows with Node.js 24 and Python 3.12 for bookings. Each reduced project still reproduces its original bug.`,
  panelTitle: "Lines of code",
  tableTitle: "Run details",
  viewsLabel: "Show results as",
  views: { chart: "Chart", table: "Table" },
  reduced: "−{percent}%",
  folder: "examples/{name}",
  removed: "{dependencies} removed",
  table: {
    example: "Project",
    lines: "Lines",
    files: "Files",
    reduced: "Line change",
    time: "Time",
    removed: "Packages removed",
  },
  footnote: "Times cover the full reduction, rounded to the nearest second.",
  examplesLink: "Try the examples",
} satisfies SectionCopy & Record<string, unknown>;
