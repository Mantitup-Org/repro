import type { PageCopy } from "@/types/copy";

/**
 * The paper behind the case study. Its text is in `src/content/paper.mdx` and
 * its numbers come from the runs described in `case-study.ts`.
 */
export const paper = {
  eyebrow: "Technical report",
  title: "Reducing real project failures to small, verified copies",
  intro: "How Repro works, and how it did on 57 bugs planted in a copy of its own website",
  byline: "The Repro contributors, Mantitup",
  date: "December 2026",
  version: "Repro 0.1.1",
  status: "Not peer reviewed",
  abstractTitle: "Abstract",
  abstract:
    "A bug is easier to fix when it can be shown in a few lines, but cutting a real project down to those lines is slow work. Repro does it automatically for JavaScript, TypeScript and Python. It removes code step by step and keeps a change only if the project still fails in the same way. We describe how it recognizes a failure, how it searches and how it checks the result. We then test it on a copy of a real website with 57 planted bugs. In five reductions it removed about 99% of the code or more, leaving between 2 and 67 lines. It traced 56 of the 57 bugs to the change that caused them and missed one. The main cost is time: each step runs the project’s own check, so slow builds make slow searches.",
  meta: {
    title: "Paper: reducing real project failures to small, verified copies",
    description:
      "A technical report on Repro: how it recognizes a failure, searches for a smaller project and verifies the result, with an evaluation on 57 planted bugs.",
  },
  href: "/case-study/paper",
  read: "Read the paper",
  contents: "Contents",
  back: "Back to the case study",
  sections: [
    { id: "introduction", title: "Introduction" },
    { id: "related-work", title: "Related work" },
    { id: "problem", title: "The problem" },
    { id: "method", title: "Method" },
    { id: "evaluation", title: "Evaluation" },
    { id: "discussion", title: "Discussion" },
    { id: "limits", title: "Limits of this study" },
    { id: "conclusion", title: "Conclusion" },
    { id: "references", title: "References" },
  ],
} satisfies PageCopy & Record<string, unknown>;

/** The steps in figure 1. The two with `repeats` form the search loop. */
export const paperSteps: { title: string; body: string; repeats?: boolean }[] = [
  { title: "Capture", body: "Run the check twice. Both runs must agree." },
  { title: "Propose", body: "Make a smaller version of the project.", repeats: true },
  { title: "Check", body: "Keep it if the failure is the same. If not, undo it.", repeats: true },
  { title: "Trim packages", body: "Remove the dependencies nothing needs now." },
  { title: "Verify", body: "Run the result twice in a clean folder." },
];

/** Seconds for each correct `repro bisect` run in the batch, by kind of check. */
export const bisectTimes: { kind: string; median: string; seconds: number[] }[] = [
  { kind: "Script that crashes", median: "11 s", seconds: [9, 10, 10, 11, 11, 11, 11, 11] },
  {
    kind: "Vitest test",
    median: "38 s",
    seconds: [34, 34, 34, 34, 35, 36, 36, 37, 37, 38, 39, 39, 39, 40, 40, 42, 42, 44, 46],
  },
  { kind: "Vite build", median: "39 s", seconds: [37, 39, 73] },
  {
    kind: "TypeScript error",
    median: "2 min",
    seconds: [104, 106, 108, 109, 112, 113, 114, 116, 117, 118, 119, 120, 120, 124, 125, 126, 127, 128, 130, 132, 132, 154],
  },
  { kind: "Next.js build", median: "8 min", seconds: [468, 488] },
];
