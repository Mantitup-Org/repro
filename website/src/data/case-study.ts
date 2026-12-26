import type { PageCopy } from "@/types/copy";
import type {
  CaseReduction,
  CaseStep,
  CaseSystem,
  ProjectFile,
} from "@/types/case-study";
import { exampleResults } from "./examples";

/**
 * The case study: Repro 0.1.1 on a copy of this website with bugs planted in
 * it, measured on Windows with Node.js 24 in December 2026. Every number comes
 * from one recorded run. Do not change one without running Repro again.
 */
export const caseStudyPage = {
  eyebrow: "Case study",
  title: "We broke our own website.",
  intro:
    "We copied the site you’re reading, hid 57 bugs in the copy and gave the errors to Repro. Here is what it found, what it missed and where it can help with your code.",
  meta: {
    title: "Case study: 57 bugs in our own website",
    description:
      "We planted 57 bugs in a copy of the Repro website, then used Repro to shrink them and find the commits behind them. See the results, the misses and where Repro helps.",
  },
} satisfies PageCopy;

const files = (...lines: number[]): ProjectFile[] => lines.map((count) => ({ lines: count }));

/**
 * Every source file in the copy, by folder, with its number of lines. The three
 * files with `kept` are what was left of the crash that the page follows.
 */
export const projectFolders: ProjectFile[][] = [
  // Components
  files(
    333, 301, 247, 232, 220, 203, 196, 175, 143, 130, 106, 98, 95, 89, 87, 83, 79, 77, 77, 76, 73, 67, 63, 62, 53,
    52, 51, 49, 48, 47, 46, 46, 43, 42, 40, 37, 36, 36, 32, 31, 30, 28, 27, 20, 17, 16, 16, 15, 10, 9, 8,
  ),
  // The text of the docs and guides
  files(98, 72, 65, 56, 56, 50, 50, 48, 48, 47, 46, 43, 43, 41, 41, 41, 40, 40, 40, 37, 35, 35, 33, 28, 26, 25, 23, 23, 17),
  // Data, configuration and types
  [
    { path: "src/config/docs.ts", lines: 143, kept: 12 },
    ...files(165, 92, 69, 68, 60, 60, 56, 53, 45, 44, 39, 39, 34, 31, 29, 27, 27, 27, 26, 24, 14, 13, 13, 13, 12, 8, 7, 7, 6, 2),
  ],
  // Pages and styles
  files(449, 140, 67, 54, 31, 21, 18, 18, 16, 15, 13, 13, 13, 8, 6, 1, 1, 1),
  // Public files and the rest
  files(622, 17, 9, 7, 6, 1, 1, 1, 1, 1),
  // Scripts, tests and widgets
  [
    { path: "scripts/lib/pages.mjs", lines: 24, kept: 13 },
    { path: "scripts/search-index.mjs", lines: 11, kept: 8 },
    ...files(27, 25, 24, 23, 23, 22, 20, 19, 16, 15, 15, 15, 15, 14, 13, 13, 12, 12, 11, 10, 10, 9, 8, 8, 7, 7, 7, 5, 5, 4, 4, 1),
  ],
  // Shared functions
  files(133, 47, 35, 32, 30, 29, 28, 28, 24, 20, 20, 20, 19, 18, 18, 15, 14, 8, 4),
];

export const projectMap = {
  label:
    "A map of the website copy. Each tile is one file, and a larger tile has more lines. Three small tiles are highlighted: the only code Repro kept.",
  before: { files: "192 files", lines: "9,244 lines" },
  after: { files: "3 files", lines: "33 lines" },
  beforeNote: "The copy of our website",
  afterNote: "What one crash needed",
  caption: "Each tile is a file. Orange marks the code Repro kept.",
  keptCaption: "These three files still produce the same crash.",
};

export const storySection = {
  title: "One bug, from error to fix",
  intro: "Here’s how we tracked down the crash in the search index.",
};

export const storySteps: CaseStep[] = [
  {
    title: "The error doesn’t say enough",
    body: "A script that builds the search index crashed. Something was undefined, but the message doesn’t say which of the 29 pages caused it, or why.",
    snippets: [
      {
        title: "Terminal",
        terminal: true,
        lines: [
          { text: "node scripts/search-index.mjs", tone: "command" },
          { text: "TypeError: Cannot read properties of undefined (reading 'toLowerCase')", tone: "error" },
          { text: "    at keywords (scripts/search-index.mjs:6:24)", tone: "error" },
        ],
      },
    ],
  },
  {
    title: "Repro removes the rest",
    body: "Repro tried 314 smaller versions in 76 seconds and kept only what still crashed the same way. Now the cause is easy to see: the page in `docs.ts` has no `tag`, and `keywords` expects one.",
    snippets: [
      {
        title: "scripts/search-index.mjs",
        lines: [
          { text: "// Builds the search index the docs sidebar would load." },
          { text: 'import { allPages } from "./lib/pages.mjs";' },
          { text: "" },
          { text: "function keywords(page) {" },
          { text: "  const tag = page.tag.toLowerCase();", tone: "mark" },
          { text: "}" },
          { text: "" },
          { text: "const index = allPages().map((page) => ({ keywords: keywords(page) }));" },
        ],
      },
      {
        title: "src/config/docs.ts, without its comment",
        lines: [
          { text: "export const docs: ContentGroup[] = [" },
          { text: "  {" },
          { text: "    items: [" },
          { text: "      {", tone: "mark" },
          { text: "      },", tone: "mark" },
          { text: "    ]," },
          { text: "  }," },
          { text: "];" },
        ],
      },
    ],
  },
  {
    title: "Then it finds the commit",
    body: "The bug was one of 20 commits, and its name gives nothing away: “Read the tag of every page”. `repro bisect` narrowed it down in six steps.",
    snippets: [
      {
        title: "Terminal",
        terminal: true,
        lines: [
          { text: 'repro bisect . --good good --run "node scripts/search-index.mjs"', tone: "command" },
          { text: "478c3c1669  PASS", tone: "ok" },
          { text: "b08455f82b  FAIL", tone: "error" },
          { text: "1c3565fa96  PASS", tone: "ok" },
          { text: "47548b96bb  FAIL", tone: "error" },
          { text: "94e016c852  FAIL", tone: "error" },
          { text: "0cc75896d8  PASS", tone: "ok" },
          { text: "First failing commit: 94e016c852" },
        ],
      },
    ],
  },
  {
    title: "You fix the original",
    body: "Repro doesn’t write the fix. It leaves you with the line, the reason and the commit, so the change is short. Make it in your project, not in the small copy.",
    snippets: [
      {
        title: "scripts/search-index.mjs",
        lines: [
          { text: "  const tag = page.tag.toLowerCase();", tone: "remove" },
          { text: '  const tag = (page.tag ?? "").toLowerCase();', tone: "add" },
        ],
      },
    ],
  },
];

export const reductionsSection = {
  title: "Explore the bug lab",
  intro: "Follow the 55 bugs Repro traced to a commit. Each one lives on a separate branch. Switch between working and broken to see how one edit affects the site.",
  columns: { bug: "Bug", before: "Before", after: "After", time: "Time" },
  footnote:
    "TypeScript errors start with fewer files because Repro copies only the files the compiler reads.",
};

export const reductions: CaseReduction[] = [
  {
    commit: "401604c4d7b0feef14f314c33bde095ab043ba92",
    report: "build-search",
    kind: "Vite build",
    error: '"formatCount" is not exported by "embed/search/format.js"',
    before: { files: 192, lines: 9244 },
    after: { files: 3, lines: 2 },
    seconds: 92,
  },
  {
    commit: "94e016c8526b0356d3c7dfe8941747cb6b97caad",
    report: "run-search",
    kind: "Crash",
    error: "Cannot read properties of undefined (reading 'toLowerCase')",
    before: { files: 192, lines: 9244 },
    after: { files: 3, lines: 33 },
    seconds: 76,
  },
  {
    commit: "10fcc3f0fe79c9b7ab7e875956e4b09d6c023ddb",
    report: "run-links",
    kind: "Link check",
    error: "/docs/quick-start links to /docs/scan-options, which does not exist",
    before: { files: 192, lines: 9244 },
    after: { files: 4, lines: 51 },
    seconds: 80,
  },
  {
    commit: "f1c940f1e22bfa4c4c2478d0ad3d73a2ae5aba9c",
    report: "ts-badge",
    kind: "TypeScript",
    error: "TS2349: This expression is not callable",
    before: { files: 118, lines: 6429 },
    after: { files: 2, lines: 20 },
    seconds: 566,
  },
  {
    commit: "01de44b3b7a634157ebcae07c8aa863e985766c7",
    report: "ts-pager",
    kind: "TypeScript",
    error: "TS2551: Property 'titel' does not exist on type 'ContentItem'",
    before: { files: 118, lines: 6429 },
    after: { files: 4, lines: 67 },
    seconds: 605,
  },
];

export const historySection = {
  title: "It traced 56 of the 57 bugs",
  intro:
    "Each bug sat among 20 commits with ordinary names. We gave Repro the error and a commit that worked, then checked its answer against the real one.",
  label: "57 bugs: 55 found by bisect, 1 found by dependencies and 1 missed.",
  outcomes: [
    { id: "bisect", count: 55, title: "Found by `repro bisect`", body: "It named the exact commit that added the bug." },
    {
      id: "dependencies",
      count: 1,
      title: "Found by `repro dependencies`",
      body: "The code was fine, but a package upgrade broke it. Repro tried older versions and found that going back from chalk 5.6.2 to 4.1.2 fixed the script.",
    },
    {
      id: "missed",
      count: 1,
      title: "Missed",
      body: "A script called itself until Node.js ran out of stack. The error changed between runs, so Repro stopped instead of guessing.",
    },
  ],
} as const;

export const troubleSection = {
  title: "What didn’t go well",
  items: [
    {
      title: "Slow checks add up",
      body: "Each step of a search runs the check again. Finding the commit behind a crash took about 10 seconds. Behind a broken Next.js build, it took about 8 minutes.",
    },
    {
      title: "Type errors took 10 minutes to shrink",
      body: "Repro stops searching after 10 minutes unless you change `--time-limit`. In the longest run, it reached that limit and returned the smallest version so far.",
    },
    {
      title: "Vitest 4 got in the way",
      body: "Repro 0.1.1 can’t shrink a Vitest 4 test inside a `describe` block. Vitest 5 works, but we stopped that run early, so the results above don’t include a test.",
    },
  ],
};

const example = (name: string) => {
  const result = exampleResults.find((item) => item.name === name);
  if (!result) throw new Error(`Missing measured example: ${name}`);
  return `${result.before.lines} lines became ${result.after.lines} in our \`${name}\` example.`;
};

export const systemsSection = {
  title: "Where Repro helps",
  intro:
    "Repro works with JavaScript, TypeScript and Python projects that have something failing: a type error, a crash, a test or a build.",
  columns: { problem: "What goes wrong", help: "What Repro gives you" },
};

export const systems: CaseSystem[] = [
  {
    title: "React and Next.js apps",
    problem: "A type error appears in one component, but the wrong value comes from another file.",
    help: "Only the components and types that disagree, without the pages and styles around them.",
    proof: example("storefront"),
    link: { label: "Reduce a React type error", href: "/guides/react-type-error" },
  },
  {
    title: "Online stores and billing",
    problem: "A discount or total is wrong, and one test among many says so.",
    help: "That one test, with just the pricing code it needs to fail.",
    proof: example("pricing"),
    link: { label: "Reduce a failing test", href: "/guides/vitest-test" },
  },
  {
    title: "Node.js services and scripts",
    problem: "A job crashes with an error like “cannot read properties of undefined”.",
    help: "The function that crashed and the data that made it crash.",
    proof: example("orders"),
    link: { label: "Reduce a Node.js crash", href: "/guides/node-crash" },
  },
  {
    title: "Build tools and bundlers",
    problem: "The production build fails, and the message points at a file you didn’t change.",
    help: "The few imports and settings that still break the build.",
    proof: example("gallery"),
    link: { label: "Reduce a Vite build error", href: "/guides/vite-build" },
  },
  {
    title: "Projects with many packages",
    problem: "Everything worked until someone updated the dependencies.",
    help: "The direct package that makes the error go away when you roll it back.",
    proof: "It found the chalk upgrade in this case study.",
    link: { label: "Find a package that broke", href: "/docs/dependency-detective" },
  },
  {
    title: "Open source libraries",
    problem: "Someone reports a bug that only happens inside their private app.",
    help: "A small project a maintainer can run, and a GitHub issue draft to go with it.",
    proof: "The draft is printed for you to review. Nothing is posted.",
    link: { label: "Share a reproduction", href: "/guides/share-a-reproduction" },
  },
];

export const largeSection = {
  title: "In a very large codebase",
  intro:
    "The more code you have, the more there is to search by hand, and the more useful a small copy is. Our copy had 9,244 lines. We haven’t measured Repro on a project with millions, so plan for this:",
  lists: [
    {
      id: "good",
      title: "Start here",
      items: [
        "TypeScript errors. Repro copies only the files the compiler reads.",
        "Scripts and tests that finish in seconds.",
        "Failures you can name, so you can skip the full scan.",
      ],
    },
    {
      id: "slow",
      title: "Expect to wait",
      items: [
        "Tests, crashes and builds copy the whole project, except packages and build output.",
        "A build that takes minutes runs again for every attempt.",
        "Dependencies stay in `package.json` with pnpm, Yarn or Bun.",
      ],
    },
    {
      id: "no",
      title: "Use something else",
      items: [
        "Bugs that don’t make anything fail. Write a failing test first.",
        "Errors that only happen in a browser.",
        "Languages other than JavaScript, TypeScript and Python.",
      ],
    },
  ],
  more: { label: "Read all the limits", href: "/docs/limits" },
} as const;

export const agentSection = {
  title: "If an AI agent fixes your bugs",
  body: [
    "For a simple mistake, an agent can read the error and fix it without Repro. In a large project it first has to find the code that matters, and every file it opens is more for it to read.",
    "Repro does that part on your computer, without AI. The agent starts from a small project that is known to fail the same way, then makes the fix in your real code.",
  ],
  before: { value: "9,244", label: "lines in the project" },
  after: { value: "33", label: "lines to start from" },
  note: "This compares the amount of code. We haven’t measured how much time or how many tokens it saves an agent.",
  link: { label: "Set up Repro for your agent", href: "/docs/ai-agents" },
};

export const methodSection = {
  title: "How we tested",
  body: "The project is real, but the bugs are planted. We put them in a separate copy, never in the live site, and added small scripts, tests and widgets so there was more to break. We used Repro 0.1.1 on Windows with Node.js 24. Each number comes from one run, so yours will differ.",
};

export const closingSection = {
  title: "Try it on a bug of your own",
  body: "This lists everything that fails in the project you’re in. Your code stays on your computer.",
  command: "npx @mantitup/repro scan .",
  link: { label: "Follow the quick start", href: "/docs/quick-start" },
};
