import { tools } from "./tools";
import { workspaceTools } from "./workspace";

export const featuresSection = {
  eyebrow: "Features",
  title: "What Repro can do.",
  intro: "The free CLI runs on your machine without a Repro account.",
  explorePro: "Explore Pro features",
  demo: "Watch a demo",
  results: "See benchmark results",
  pro: "Compare plans",
};

export const coreFeatures = [
  {
    id: "failures",
    title: "Failure detection",
    description: "Find TypeScript errors, Python and Node.js crashes, failing tests and broken builds.",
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
  { id: "output", href: "#output", title: "Runnable export" },
  ...tools.map(({ id, title }) => ({ id, href: `#feature-${id}`, title })),
  { id: "safety", href: "#safety", title: "Local processing" },
  { id: "wrong", href: "/docs/wrong-output", title: "Wrong output" },
  { id: "api", href: "/docs/api-errors", title: "API recording and replay" },
] as const;

export const proOverview = [
  { slug: "pro", title: "Sharing and team review", summary: "Send a private link, discuss the bug and draft a regression test." },
  ...workspaceTools,
] as const;
