import type { FailureKind } from "@/types/failures";
import type { SectionCopy } from "@/types/copy";

/**
 * The kinds of failure Repro can keep while it shrinks a project. Each one
 * points at the example project that shows it; its measured numbers come
 * from `exampleResults` in ./examples.
 */

export const failureKinds: FailureKind[] = [
  {
    id: "diagnostic",
    title: "TypeScript errors",
    option: "--diagnostic TS2322",
    description: "The same error code, file and message. Tested with TypeScript 5.9, 7.0 and 7.1.",
    href: "/docs/typescript-errors",
    keeps: ["The same error code", "In the same file", "With the same message"],
    example: "shop",
    command: "repro reduce examples/shop --diagnostic TS2322 --out ../shop-repro",
    output: "src/cart.ts(22,11): error TS2322: Type 'string' is not assignable to type 'number'.",
  },
  {
    id: "run",
    title: "Uncaught errors",
    option: '--run "node src/index.js"',
    description: "The same message, thrown by a function with the same name, from any Node.js command.",
    href: "/docs/runtime-errors",
    keeps: ["The same error message", "Thrown by a function with the same name"],
    example: "orders",
    command: 'repro reduce examples/orders --run "node src/index.js" --out ../orders-repro',
    output:
      "TypeError: Cannot read properties of undefined (reading 'code')\n    at discountFor (src/discounts.js:11:29)",
  },
  {
    id: "test",
    title: "Failing tests",
    option: '--test "discount code"',
    description: "The same Vitest or Jest test with the same failure message. Only that test runs.",
    href: "/docs/failing-tests",
    keeps: ["The same Vitest or Jest test", "With the same failure message"],
    example: "pricing",
    command: 'repro reduce examples/pricing --test "discount code" --out ../pricing-repro',
    output:
      "FAIL  tests/cart.test.ts > cart totals > applies a discount code\nAssertionError: expected 239 to be 240",
  },
  {
    id: "build",
    title: "Build failures",
    option: '--build "npx vite build"',
    description: "The same error line from Vite, Next.js with webpack, or any build command.",
    href: "/docs/build-failures",
    keeps: ["The same error line", "The first one the build prints, unless you pick another"],
    example: "gallery",
    command: 'repro reduce examples/gallery --build "npx vite build" --out ../gallery-repro',
    output: '[MISSING_EXPORT] "formatDate" is not exported by "src/dates.ts".',
  },
];

/** The text around the tabs. */
export const failuresSection = {
  eyebrow: "What it reduces",
  title: "Four kinds of failure, one command.",
  intro:
    "Pick the failure, or let `repro scan` find them. Repro keeps exactly that failure while everything around it goes.",
  tabsLabel: "Kinds of failure",
  folder: "examples/{name}",
  keeps: "Stays the same",
  measured: "Measured",
  took: "In {time}.",
  tookWithNote: "In {time}. {note}.",
  docs: "Read the docs",
} satisfies SectionCopy & Record<string, string>;
