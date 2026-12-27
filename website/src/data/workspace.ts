export const workspaceTools = [
  {
    slug: "playground",
    title: "TypeScript and Python playground",
    summary: "Run Python or check TypeScript in your browser.",
    headline: "Try a fix in the browser.",
    description: "Edit a copy of a shared project. Run the failing Python command or check the TypeScript diagnostic, then reset the files to try another fix.",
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
    summary: "Compare Python failures or TypeScript diagnostics across machines.",
    headline: "Does it fail elsewhere?",
    description: "Run the same Python command or TypeScript check on each machine. Import the reports to see which operating systems and runtime versions reproduce the bug.",
  },
  {
    slug: "github-actions",
    title: "GitHub Actions",
    summary: "Check two Python or Node.js versions on three operating systems.",
    headline: "One workflow, six checks.",
    description: "Use a trusted private repository to check Linux, Windows and macOS with Python 3.11 and 3.14 or Node.js 24 and 26. Run on demand or schedule weekly checks, then import the combined report.",
  },
  {
    slug: "production-errors",
    title: "Production errors",
    summary: "Trace a Python or Node.js crash to a matching reproduction.",
    headline: "Have you seen this crash?",
    description: "Match Python and Node.js errors to shared reproductions by message. For Node.js reports with replay data, rerun the failed request locally.",
  },
] as const;
