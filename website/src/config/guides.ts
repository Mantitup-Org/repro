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
        title: "Your first reduction",
        description: "Shrink a TypeScript error in the example shop from 55 lines to 18.",
        tag: "TypeScript",
      },
      {
        slug: "share-a-reproduction",
        title: "Share a reproduction",
        description: "Check the folder, then open an issue a maintainer can act on.",
        tag: "Workflow",
      },
    ],
  },
  {
    title: "By kind of bug",
    items: [
      {
        slug: "react-type-error",
        title: "A type error in a React app",
        description: "Reduce a Vite and React project to the one component behind the error.",
        tag: "TypeScript",
      },
      {
        slug: "node-crash",
        title: "A crash in a Node.js script",
        description: "Turn an uncaught TypeError into a 20-line script.",
        tag: "Runtime",
      },
      {
        slug: "vitest-test",
        title: "A failing Vitest test",
        description: "Keep one test and the code it needs, and drop unused packages.",
        tag: "Tests",
      },
      {
        slug: "vite-build",
        title: "A Vite build error",
        description: "Reduce a missing export that breaks the production build.",
        tag: "Build",
      },
      {
        slug: "nextjs-build",
        title: "A Next.js build error",
        description: "Reduce a failing next build, and why it needs webpack.",
        tag: "Build",
      },
    ],
  },
];
