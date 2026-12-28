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
    description: "The compiler reports the same error code and message in the same file, even when the line number changes.",
    href: "/docs/typescript-errors",
    example: "shop",
    command: "repro reduce examples/shop --diagnostic TS2322 --out ../shop-repro",
    output: "src/cart.ts(22,11): error TS2322: Type 'string' is not assignable to type 'number'.",
  },
  {
    id: "python",
    title: "Python exceptions",
    option: '--run "python main.py"',
    description: "A missing voucher returns None. Repro keeps the same AttributeError in total() when the code reads .percent.",
    href: "/docs/quick-start?lang=python",
    example: "bookings",
    command: 'repro reduce examples/bookings --run "python main.py" --out ../bookings-repro',
    output: "  File \"bookings/prices.py\", line 23, in total\n    percent = vouchers.find(booking.voucher).percent\nAttributeError: 'NoneType' object has no attribute 'percent'",
  },
  {
    id: "run",
    title: "Node.js errors",
    option: '--run "node src/index.js"',
    description: "Node.js reports the same error message from a function with the same name, even if the code moves.",
    href: "/docs/runtime-errors",
    example: "orders",
    command: 'repro reduce examples/orders --run "node src/index.js" --out ../orders-repro',
    output:
      "TypeError: Cannot read properties of undefined (reading 'code')\n    at discountFor (src/discounts.js:11:29)",
  },
  {
    id: "test",
    title: "Failing tests",
    option: '--test "discount code"',
    description: "Repro runs just the selected Vitest, Jest, pytest or unittest test and checks that it fails with the same message.",
    href: "/docs/failing-tests",
    example: "pricing",
    command: 'repro reduce examples/pricing --test "discount code" --out ../pricing-repro',
    output:
      "FAIL  tests/cart.test.ts > cart totals > applies a discount code\nAssertionError: expected 239 to be 240",
  },
  {
    id: "build",
    title: "Build failures",
    option: '--build "npx vite build"',
    description: "The build prints the same error line. Repro tracks the first error unless you choose another one.",
    href: "/docs/build-failures",
    example: "gallery",
    command: 'repro reduce examples/gallery --build "npx vite build" --out ../gallery-repro',
    output: '[MISSING_EXPORT] "formatDate" is not exported by "src/dates.ts".',
  },
];

/** The text around the tabs. */
export const failuresSection = {
  eyebrow: "What it reduces",
  title: "Which failure do you want to keep?",
  intro: "Choose a failure or let `repro scan` find one.",
  previewIntro: "See how much code Repro removes while keeping the same error.",
  tabsLabel: "Kinds of failure",
  pause: "Pause autoplay",
  play: "Start autoplay",
  folder: "examples/{name}",
  keeps: "What stays the same",
  took: "About {seconds} seconds",
  docs: "Read the docs",
} satisfies SectionCopy & Record<string, string>;
