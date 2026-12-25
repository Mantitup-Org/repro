export const workspaceTools = [
  {
    slug: "playground",
    title: "TypeScript playground",
    summary: "Edit a shared example and check types in your browser.",
    headline: "Try a fix in the browser.",
    description: "Open a shared type error and edit a temporary copy. Check whether the original diagnostic disappears, then reset the files to try another approach.",
  },
  {
    slug: "time-machine",
    title: "Time Machine",
    summary: "Compare files and errors across two versions of a bug.",
    headline: "See what changed.",
    description: "Compare two active uploads side by side. See which files changed and trace a new error to the lines that differ.",
  },
  {
    slug: "environment-matrix",
    title: "Environment matrix",
    summary: "Compare the same type check across machines and Node.js versions.",
    headline: "Does it fail elsewhere?",
    description: "Run the same TypeScript check on your machines. Import the reports to compare operating systems, architectures and Node.js versions.",
  },
  {
    slug: "github-actions",
    title: "GitHub Actions",
    summary: "Run six checks on Linux, Windows and macOS from one workflow.",
    headline: "One workflow, six checks.",
    description: "Use a trusted private repository to check Linux, Windows and macOS with Node.js 24 and 26. Run on demand or schedule weekly checks, then import the combined report.",
  },
  {
    slug: "production-errors",
    title: "Production errors",
    summary: "Trace a Node.js crash to a matching reproduction.",
    headline: "Have you seen this crash?",
    description: "Track failed requests and crashes in your Node.js app. Open a matching reproduction or use a recorded request to recreate the failure locally.",
  },
] as const;
