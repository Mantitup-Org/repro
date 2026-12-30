import type { ContentGroup } from "@/types/content";

/**
 * Step-by-step guides. Each item needs a file with the same slug in
 * `src/content/guides`.
 */
export const guides: ContentGroup[] = [
  {
    title: "Start here",
    items: [
      {
        slug: "first-reduction",
        title: "Reduce a TypeScript error (TS2322)",
        description: "Shrink the shop example from 55 lines to 18 and keep the same TypeScript error.",
        tag: "TypeScript",
      },
      {
        slug: "share-a-reproduction",
        title: "Share a reproduction",
        description: "Verify the reduced project and write an issue a maintainer can reproduce.",
        tag: "Workflow",
      },
      {
        slug: "minimal-reproducible-example",
        title: "Create a minimal reproducible example",
        description: "Learn what a maintainer needs, how to cut a bug down by hand and how to do it automatically.",
        tag: "Basics",
      },
      {
        slug: "test-case-reduction-tools",
        title: "Choose a test case reduction tool",
        description: "Compare the tools for a failing project, a compiler input or a bug you can show in a browser.",
        tag: "Workflow",
      },
    ],
  },
  {
    title: "Browse by bug type",
    items: [
      {
        slug: "react-type-error",
        title: "A type error in a React app",
        description: "Trace a price passed as a string to a component that expects a number.",
        tag: "TypeScript",
      },
      {
        slug: "node-crash",
        title: "A crash in a Node.js script",
        description: "Isolate a missing coupon that causes a TypeError in a 20-line script.",
        tag: "Runtime",
      },
      {
        slug: "python-crash",
        title: "An exception in a Python program",
        description: "Follow an AttributeError on None from 11 files to a single script.",
        tag: "Runtime",
      },
      {
        slug: "vitest-test",
        title: "A failing Vitest test",
        description: "Keep the failing discount test and remove the four passing tests.",
        tag: "Tests",
      },
      {
        slug: "pytest-failure",
        title: "A failing pytest test with fixtures",
        description: "Reduce a weekly discount failure from 11 Python files to one and replay the same assertion.",
        tag: "Tests",
      },
      {
        slug: "vite-build",
        title: "A Vite build error",
        description: "Find the missing export that breaks the gallery’s production build.",
        tag: "Build",
      },
      {
        slug: "nextjs-build",
        title: "A Next.js build error",
        description: "Use webpack to isolate a build failure after a Next.js upgrade.",
        tag: "Build",
      },
    ],
  },
];
