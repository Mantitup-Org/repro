import type { ExampleResult } from "@/types/examples";

/**
 * Measured results from the example projects in the repository, on Windows
 * with Node.js 24. Update them when a new release changes the numbers.
 */

export const exampleResults: ExampleResult[] = [
  {
    name: "storefront",
    kind: "TypeScript error in a React app",
    command: "--project tsconfig.app.json --diagnostic TS2322",
    before: { files: 13, lines: 240 },
    after: { files: 1, lines: 30 },
    seconds: 25,
    removed: ["react", "react-dom", "vite", "@types/react", "@types/node"],
    note: "React, React DOM, Vite and two type packages removed",
  },
  {
    name: "bookings",
    kind: "Python AttributeError",
    command: '--run "python main.py"',
    before: { files: 11, lines: 172 },
    after: { files: 1, lines: 54 },
    seconds: 58,
    removed: ["pytest", "requests"],
  },
  {
    name: "shop",
    kind: "TypeScript error",
    command: "--diagnostic TS2322",
    before: { files: 4, lines: 55 },
    after: { files: 1, lines: 18 },
    seconds: 11,
    removed: [],
  },
  {
    name: "orders",
    kind: "Uncaught error in Node.js",
    command: '--run "node src/index.js"',
    before: { files: 7, lines: 97 },
    after: { files: 1, lines: 20 },
    seconds: 12,
    removed: [],
  },
  {
    name: "pricing",
    kind: "Failing Vitest test",
    command: '--test "discount code"',
    before: { files: 7, lines: 122 },
    after: { files: 1, lines: 32 },
    seconds: 75,
    removed: ["typescript"],
    note: "typescript removed from the dependencies",
  },
  {
    name: "gallery",
    kind: "Failing Vite build",
    command: '--build "npx vite build"',
    before: { files: 7, lines: 70 },
    after: { files: 4, lines: 12 },
    seconds: 100,
    removed: ["nanoid", "typescript"],
    note: "nanoid and typescript removed",
  },
];
