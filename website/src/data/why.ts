import type { LinkCopy } from "@/types/copy";
import type { WhyColumn, WhyRow } from "@/types/why";

/**
 * The "Why Repro" section on the home page: an example written from scratch,
 * by hand or by an AI assistant, against one Repro cut down from the real
 * project. Each row compares the same point.
 */
export const whyRows: WhyRow[] = [
  {
    topic: "The code",
    rewritten: "New code that looks like your bug",
    reduced: "Your own code, minus what the bug does not need",
  },
  {
    topic: "The failure",
    rewritten: "May fail differently, or not at all",
    reduced: "The same error code, file and message at every step",
  },
  {
    topic: "Checked",
    rewritten: "By eye, if at all",
    reduced: "Replayed twice in a clean folder",
  },
  {
    topic: "Run it again",
    rewritten: "Different every time you ask",
    reduced: "The same project gives the same result",
  },
  {
    topic: "Your code",
    rewritten: "Often pasted into an online service",
    reduced: "Stays on your computer",
  },
];

/** The two columns. The component adds an icon to each. */
export const whyColumns: WhyColumn[] = [
  { key: "rewritten", title: "Written from scratch", caption: "By hand or by an AI assistant" },
  { key: "reduced", title: "Reduced by Repro", caption: "Cut down from your real project" },
];

export const whySection = {
  eyebrow: "Why Repro",
  title: "The same bug, not a lookalike.",
  intro:
    "A small example only helps if it fails the way your project does. Repro never writes new code: it takes yours away until only the failure is left, and proves it at every step.",
  ai: "Repro is not an AI, and it works well with one: an assistant given 30 lines has far less to guess than one given the whole project.",
  more: { label: "Why Repro, in detail", href: "/docs/why-repro" } satisfies LinkCopy,
};
