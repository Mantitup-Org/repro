import type { Unit } from "@/types/copy";

/** Words and labels that many components share. */
export const units = {
  line: ["line", "lines"],
  file: ["file", "files"],
  dependency: ["dependency", "dependencies"],
} as const satisfies Record<string, Unit>;

export const words = {
  before: "Before",
  after: "After",
  /** A rounded wall-clock time. */
  time: "about {seconds} seconds",
  seconds: "{seconds} s",
  none: "—",
};

export const copyLabels = {
  copy: "Copy to clipboard",
  copied: "Copied",
};

/** The labels of code blocks, by the language of the fence. */
export const codeLabels: Record<string, string> = {
  sh: "Terminal",
  bash: "Terminal",
  shell: "Terminal",
  powershell: "PowerShell",
  text: "Output",
  prompt: "Prompt",
  json: "JSON",
  ts: "TypeScript",
  tsx: "TypeScript",
  js: "JavaScript",
  py: "Python",
  python: "Python",
};

export const codeFallbackLabel = "Code";

/** The docs and guides around each page. */
export const contentLabels = {
  /** Shown on small screens, above the page list. */
  docs: "Docs",
  guides: "Guides",
  pages: "Pages",
  pager: "Previous and next",
  previous: "Previous",
  next: "Next",
  edit: "Edit this page on GitHub",
};

/** The theme button in the header. Each press moves to the next theme. */
export const themeLabels = {
  group: "Theme",
  light: "Light",
  dark: "Dark",
  system: "System",
  /** Read out and shown on hover, e.g. "Theme: System. Switch to Light". */
  button: "{group}: {current}. Switch to {next}",
};
