import type { ContentGroup } from "@/types/content";
import { workspaceTools } from "@/data/workspace";

/**
 * The documentation, in reading order. Each item needs a file with the same
 * slug in `src/content/docs`. The first item is the docs home page.
 */
export const docs: ContentGroup[] = [
  {
    title: "Getting started",
    items: [
      {
        slug: "introduction",
        title: "Introduction",
        description: "What Repro does and when to use it.",
      },
      {
        slug: "why-repro",
        title: "Why Repro",
        description: "What a reduced example promises that a rewritten one cannot.",
      },
      {
        slug: "installation",
        title: "Installation",
        description: "Install Repro and what it needs.",
      },
      {
        slug: "quick-start",
        title: "Quick start",
        description: "Find and reduce your first bug in two commands.",
      },
      {
        slug: "ai-agents",
        title: "Use with AI agents",
        description: "A prompt and a skill that let a coding agent run Repro for you.",
      },
    ],
  },
  {
    title: "Repro Pro",
    items: [
      {
        slug: "pro",
        title: "Sharing and teams",
        description: "Share a reproduction, manage access and work with your team.",
      },
      ...workspaceTools.map(({ slug, title, summary }) => ({
        slug,
        title: slug === "playground" ? "Playground" : title,
        description: summary,
      })),
    ],
  },
  {
    title: "Commands",
    items: [
      {
        slug: "scan",
        title: "repro scan",
        description: "Find every failure in a project and reduce the ones you choose.",
      },
      {
        slug: "reduce",
        title: "repro reduce",
        description: "Reduce one failure that you name.",
      },
      {
        slug: "crash",
        title: "repro crash",
        description: "Catch an error in a running Python or Node.js app and reduce it.",
      },
      {
        slug: "api-requests",
        title: "repro api",
        description: "Save requests to your app, see which answers are wrong and shrink the code behind them.",
      },
      {
        slug: "browser-errors",
        title: "Browser errors",
        description: "Report the errors in your visitors' browsers.",
      },
      {
        slug: "bisect",
        title: "repro bisect",
        description: "Find the Git commit where a check started failing.",
      },
      {
        slug: "dependency-detective",
        title: "repro dependencies",
        description: "Test earlier npm versions against the same failure.",
      },
      {
        slug: "issue",
        title: "repro issue",
        description: "Create a local GitHub issue draft from a reproduction.",
      },
      {
        slug: "mcp",
        title: "repro mcp",
        description: "Let your agent scan and reduce failures in one project.",
      },
      {
        slug: "options",
        title: "Options",
        description: "Every option, and its default.",
      },
    ],
  },
  {
    title: "Failures",
    items: [
      {
        slug: "typescript-errors",
        title: "TypeScript errors",
        description: "Keep one compiler error, such as TS2322.",
      },
      {
        slug: "runtime-errors",
        title: "Runtime errors",
        description: "Keep an uncaught error from a Node.js or Python command.",
      },
      {
        slug: "wrong-output",
        title: "Wrong output",
        description: "Keep a wrong line, such as Total: NaN, from a command that does not fail.",
      },
      {
        slug: "api-errors",
        title: "API errors",
        description: "Record real API answers once, then reduce the bug offline.",
      },
      {
        slug: "failing-tests",
        title: "Failing tests",
        description: "Keep one failing Vitest, Jest, pytest or unittest test.",
      },
      {
        slug: "build-failures",
        title: "Build failures",
        description: "Keep an error from Vite, Next.js or any build command.",
      },
    ],
  },
  {
    title: "Concepts",
    items: [
      {
        slug: "how-it-works",
        title: "How it works",
        description: "How Repro decides what to keep.",
      },
      {
        slug: "dependencies",
        title: "Dependency reduction",
        description: "How unused packages leave package.json, the lockfile and Python manifests.",
      },
      {
        slug: "speed",
        title: "Speed",
        description: "Why most reductions take seconds, not hours.",
      },
    ],
  },
  {
    title: "Reference",
    items: [
      {
        slug: "safety",
        title: "Safety and privacy",
        description: "What Repro runs, copies and never touches.",
      },
      {
        slug: "limits",
        title: "Limits",
        description: "What Repro does not do yet.",
      },
      {
        slug: "contributing",
        title: "Contributing",
        description: "Build, test and change Repro.",
      },
    ],
  },
];
