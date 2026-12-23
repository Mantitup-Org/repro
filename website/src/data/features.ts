import { tools } from "./tools";

export const featuresSection = {
  eyebrow: "Features",
  title: "What Repro can do.",
  intro: "The free CLI runs on your machine without a Repro account.",
  demo: "Watch a scan",
  results: "See benchmark results",
  pro: "Preview Repro Pro",
};

export const coreFeatures = [
  {
    id: "failures",
    title: "Failure detection",
    description: "Find TypeScript errors, runtime crashes, failing tests and broken builds.",
  },
  {
    id: "process",
    title: "Code reduction",
    description: "Run checks in parallel to trim unused code, files and packages.",
  },
  {
    id: "verification",
    title: "Verified replay",
    description: "Check that the smaller project still fails in the same way.",
  },
] as const;

export const moreFeatures = [
  { id: "output", anchor: "output", title: "Runnable export" },
  ...tools.map(({ id, title }) => ({ id, anchor: `feature-${id}`, title })),
  { id: "safety", anchor: "safety", title: "Local processing" },
] as const;
