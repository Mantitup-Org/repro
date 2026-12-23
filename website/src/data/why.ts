import type { LinkCopy } from "@/types/copy";
import type { WhyColumn, WhyRow } from "@/types/why";

/**
 * The "Why Repro" section on the home page: an example written from scratch,
 * by hand or by an AI assistant, against one Repro cut down from the real
 * project. Each row compares the same point.
 */
export const whyRows: WhyRow[] = [
  {
    topic: "Starting point",
    rewritten: "You write a new example",
    reduced: "Repro trims your existing code",
  },
  {
    topic: "Failure",
    rewritten: "The example may trigger a different error",
    reduced: "Each change must preserve the same failure",
  },
  {
    topic: "Verification",
    rewritten: "You check the result yourself",
    reduced: "Repro runs it twice in a clean folder",
  },
  {
    topic: "Repeatability",
    rewritten: "Each rewrite can produce different code",
    reduced: "The same project gives the same reduction",
  },
  {
    topic: "Privacy",
    rewritten: "Online tools may need your source code",
    reduced: "Your code stays on your computer",
  },
];

/** The two columns. The component adds an icon to each. */
export const whyColumns: WhyColumn[] = [
  { key: "rewritten", title: "Written from scratch", caption: "By hand or by an AI assistant" },
  { key: "reduced", title: "Reduced by Repro", caption: "From your original project" },
];

export const whySection = {
  eyebrow: "Why Repro",
  title: "The same bug, not a lookalike.",
  intro:
    "Repro removes code a little at a time. It keeps each change only if the smaller project still reproduces the failure you picked.",
  ai: "Using an AI assistant? Give it the reduced example so it can focus on the code that triggers the bug.",
  more: { label: "Why Repro, in detail", href: "/docs/why-repro" } satisfies LinkCopy,
};
