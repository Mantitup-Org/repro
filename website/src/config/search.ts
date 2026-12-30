/**
 * What search engines and link previews show for each page. A heading such as
 * "Runtime errors" is clear inside the docs, but says too little in a list of
 * results. A page without an entry uses its heading and summary.
 *
 * Aim for a title of up to 52 characters, since " · Repro" is added to it, and
 * a description of 110 to 160. Say only what the page itself says.
 */
export const search: Record<string, { title: string; description: string }> = {
  "/": {
    title: "Repro by Mantitup | Minimal reproduction CLI",
    description:
      "Create a minimal reproducible example from a failing JavaScript, TypeScript or Python project. Repro runs locally and checks the failure twice.",
  },
  "/install": {
    title: "Install Repro on Windows, macOS or Linux",
    description:
      "Install the Repro command-line tool from npm, or run it once with npx. It needs Node.js 18 or later and uses the packages your project already has.",
  },
  "/pricing": {
    title: "Pricing: free open-source CLI and Repro Pro",
    description:
      "The Repro CLI is free and open source. Repro Pro adds private sharing, a shared bug history for your team, regression tests and priority support.",
  },
  "/guides": {
    title: "Guides: reduce TypeScript, Python and build errors",
    description:
      "Step-by-step guides that take a real bug from its first error to a small project you can share: TypeScript, React, Node.js, Python, Vitest, Vite and Next.js.",
  },
  "/case-study": {
    title: "Case study: finding 57 bugs planted in a website",
    description:
      "We planted 57 bugs in a copy of our own website, then used Repro to shrink them and find the commits behind them. See the results and the misses.",
  },
  "/case-study/paper": {
    title: "Paper: automatic test-case reduction for projects",
    description:
      "A technical report on Repro: how it recognizes a failure, searches for a smaller project and verifies the result, with an evaluation on 57 planted bugs.",
  },

  "/docs": {
    title: "Documentation: from a big bug to a small example",
    description:
      "What Repro does, what a reproduction folder holds and when to use it. For compiler errors, crashes, failing tests and builds in JS, TypeScript and Python.",
  },
  "/docs/why-repro": {
    title: "Why reduce a bug instead of rewriting it",
    description:
      "An example written from scratch can fail for a different reason, or not at all. Repro only removes code from your real project and keeps the same failure.",
  },
  "/docs/installation": {
    title: "Installation, requirements and platforms",
    description:
      "Install Repro with npm or run it with npx. Covers Node.js and Python versions, virtual environments, supported platforms, updating and uninstalling.",
  },
  "/docs/quick-start": {
    title: "Quick start: reduce your first bug",
    description:
      "Find a failure and shrink it to a small, verified project in two commands. Follow along with a TypeScript build error or a Python exception.",
  },
  "/docs/ai-agents": {
    title: "Minimal reproductions with Claude Code and Cursor",
    description:
      "A prompt and a skill that let Claude Code, Cursor, Codex or GitHub Copilot run Repro, so the result is your own code and not an invented example.",
  },
  "/docs/pro": {
    title: "Share a bug reproduction privately with your team",
    description:
      "Upload a reduced project with Repro Pro, choose who can open it, set when it expires and keep a shared history of your team's bugs.",
  },
  "/docs/playground": {
    title: "TypeScript and Python playground for shared bugs",
    description:
      "Open a shared reproduction in your browser, edit a copy and check whether the original TypeScript or Python failure still appears. Editing needs Repro Pro.",
  },
  "/docs/time-machine": {
    title: "Compare two versions of a bug",
    description:
      "Put two uploads of the same bug side by side and see which files and errors changed between them. Time Machine is part of Repro Pro.",
  },
  "/docs/environment-matrix": {
    title: "Compare a bug across machines and versions",
    description:
      "Run one reproduction on several machines, then compare the Python failures or TypeScript diagnostics to find what differs between environments.",
  },
  "/docs/github-actions": {
    title: "Test a bug on Linux, Windows and macOS in CI",
    description:
      "Check one shared bug on three operating systems with two Node.js or Python versions, using a GitHub Actions workflow from Repro Pro.",
  },
  "/docs/production-errors": {
    title: "Track Node.js and Python errors in production",
    description:
      "Report failed requests and uncaught errors from a Node.js or Python app, then match a crash to a reproduction you can run on your own computer.",
  },
  "/docs/scan": {
    title: "repro scan: find every failure in a project",
    description:
      "Use repro scan to list the compiler errors, failing tests and broken builds in a project, choose the ones that matter and reduce each to a small folder.",
  },
  "/docs/reduce": {
    title: "repro reduce: shrink one failure you name",
    description:
      "Use repro reduce with a TypeScript error code, a command, a test name or a build, and get the smallest project Repro finds that still fails that way.",
  },
  "/docs/crash": {
    title: "Reproduce a server crash with repro crash",
    description:
      "Catch a 5xx error in a running Node.js or Python app, replay the same request with the same answers and reduce the code behind it. No test needed first.",
  },
  "/docs/api-requests": {
    title: "repro api: find and reduce wrong API answers",
    description:
      "Save requests to your app with what their answers should be, see which ones are wrong and shrink the code behind a bad answer to a small project.",
  },
  "/docs/browser-errors": {
    title: "Report JavaScript errors from visitors' browsers",
    description:
      "Add one small script to see the JavaScript errors your visitors run into, with the kind of page, the browser and what they did before the error.",
  },
  "/docs/bisect": {
    title: "Find the Git commit that broke a test or build",
    description:
      "repro bisect searches your Git history for the first commit where a test, build, command or compiler check fails, and checks each revision twice.",
  },
  "/docs/dependency-detective": {
    title: "Find the npm update that broke your project",
    description:
      "repro dependencies tries earlier versions of your direct npm packages against the same failure and lists the versions where the check passes again.",
  },
  "/docs/issue": {
    title: "Write a GitHub issue from a reproduction",
    description:
      "repro issue turns a reduced project into a Markdown bug report with the commands, the failure and the tool versions. It is written on your computer.",
  },
  "/docs/mcp": {
    title: "MCP server for reducing bugs with a coding agent",
    description:
      "Connect a coding agent to one trusted project through Repro's local MCP server, so that it can list the failures and reduce the one you choose.",
  },
  "/docs/options": {
    title: "Command-line options and defaults",
    description:
      "Every option of the Repro command line with its default: choosing a failure, time limits, environment variables, output folders and clean installs.",
  },
  "/docs/typescript-errors": {
    title: "Minimal reproduction of a TypeScript error",
    description:
      "Shrink a project to the code behind one TypeScript error, such as TS2322, using the project's own compiler and the same error code, file and message.",
  },
  "/docs/runtime-errors": {
    title: "Minimal reproduction of a Node.js or Python error",
    description:
      "Shrink a project to the code behind an uncaught error. Repro keeps the same message, thrown by the same function, from a Node.js or Python command.",
  },
  "/docs/wrong-output": {
    title: "Reduce a bug that prints the wrong result",
    description:
      "Some bugs print no error, only a wrong line such as Total: NaN. Give Repro the wrong text and it keeps just the code that still prints that line.",
  },
  "/docs/api-errors": {
    title: "Reproduce API bugs offline with recorded answers",
    description:
      "Record the real API answers once, then reduce a crash or a wrong result against the recording. The search works offline and gives the same result each time.",
  },
  "/docs/failing-tests": {
    title: "Isolate a failing Vitest, Jest or pytest test",
    description:
      "Shrink a project to one failing Vitest, Jest, pytest or unittest test and the code it needs, while the same test keeps failing with the same message.",
  },
  "/docs/build-failures": {
    title: "Isolate a Vite or Next.js build error",
    description:
      "Shrink a project to the code behind a failing build. Works with Vite, Next.js, mypy and any other command that prints the same error each time.",
  },
  "/docs/how-it-works": {
    title: "How automatic bug reduction works",
    description:
      "How Repro checks a failure, tries smaller versions of your project, undoes any change that alters the failure and verifies the result in a clean folder.",
  },
  "/docs/dependencies": {
    title: "Remove unused packages from a reproduction",
    description:
      "How Repro takes the packages a failure does not need out of package.json, an npm lockfile or Python requirements, and which lockfiles it leaves alone.",
  },
  "/docs/speed": {
    title: "How fast is reducing a bug?",
    description:
      "Why most reductions take seconds and not hours, which checks are slow, and what you can do when a test or a build takes a long time.",
  },
  "/docs/safety": {
    title: "Safety and privacy: what runs and what is copied",
    description:
      "Repro reduces copies of your project and uploads nothing unless you choose to. See what each command runs, what is copied and which files are left out.",
  },
  "/docs/limits": {
    title: "Limits: what Repro cannot reduce yet",
    description:
      "The languages, frameworks and kinds of bug that Repro does not support yet, and what to try when a failure cannot be reduced.",
  },
  "/docs/contributing": {
    title: "Contribute to Repro: build, test and change it",
    description:
      "How to build Repro from source, run its tests, find your way around the Rust code and make common changes to it.",
  },

  "/guides/first-reduction": {
    title: "Create a minimal TypeScript reproduction for TS2322",
    description:
      "Shrink a small shop project from 55 lines to 18 while the same TS2322 error stays, then check the result the way a maintainer would.",
  },
  "/guides/share-a-reproduction": {
    title: "How to share a bug reproduction in an issue",
    description:
      "Check that a reproduction is verified, remove private details, push the folder and write a bug report that a maintainer can run.",
  },
  "/guides/minimal-reproducible-example": {
    title: "How to create a minimal reproducible example",
    description:
      "What makes a minimal reproducible example useful, how to cut one down by hand, and how to do it automatically for JavaScript, TypeScript and Python.",
  },
  "/guides/test-case-reduction-tools": {
    title: "Test case reduction tools and when to use them",
    description:
      "Compare Repro, Picire, JS Delta and C-Vise by the input you need to shrink, the failure you want to keep and how you plan to share it.",
  },
  "/guides/pytest-failure": {
    title: "Minimize a failing pytest test with fixtures",
    description:
      "Turn a Python project with 11 source files into one pytest file. Run the original test, reduce its fixtures and check the same assertion in a clean folder.",
  },
  "/guides/react-type-error": {
    title: "Isolate a TypeScript error in a React app",
    description:
      "Follow a TypeScript error in a React and Vite app: a price passed as a string to a component that expects a number, reduced from 13 files to 1.",
  },
  "/guides/node-crash": {
    title: "Isolate a Node.js crash in a 20-line script",
    description:
      "Follow a Node.js TypeError, \"Cannot read properties of undefined\", from a 7-file program to one 20-line script that still crashes the same way.",
  },
  "/guides/python-crash": {
    title: "Isolate a Python exception in one file",
    description:
      "Follow a Python AttributeError, \"'NoneType' object has no attribute\", from an 11-file program to a single script that still fails the same way.",
  },
  "/guides/vitest-test": {
    title: "Isolate one failing Vitest test",
    description:
      "Shrink a project to its one failing Vitest test and the code that test needs, and leave out the four tests that pass.",
  },
  "/guides/vite-build": {
    title: "Isolate a Vite MISSING_EXPORT build error",
    description:
      "Reduce a failing Vite production build to the import that breaks it: a function that is not exported by the file it comes from.",
  },
  "/guides/nextjs-build": {
    title: "Isolate a Next.js build error after an upgrade",
    description:
      "Reduce a Next.js build that fails after an upgrade. Shows the webpack command to use, how long it takes and which time limits to set.",
  },
};
