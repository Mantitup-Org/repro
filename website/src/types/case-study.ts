import type { Copy, LinkCopy } from "./copy";

/** A source file of the project: its lines, and how many Repro kept. */
export type ProjectFile = { lines: number } & (
  | { kept: number; path: string }
  | { kept?: undefined; path?: undefined }
);

export interface SnippetLine {
  text: string;
  tone?: "command" | "error" | "ok" | "mark" | "add" | "remove";
}

export interface CodeSnippet {
  title: string;
  /** A terminal is dark in both themes. */
  terminal?: boolean;
  lines: SnippetLine[];
}

/** One step of the bug that the case study follows from error to fix. */
export interface CaseStep {
  title: Copy;
  body: Copy;
  snippets: CodeSnippet[];
}

/** A bug from the website copy, before and after `repro reduce`. */
export interface CaseReduction {
  commit: string;
  report: string;
  kind: string;
  error: string;
  before: { files: number; lines: number };
  after: { files: number; lines: number };
  seconds: number;
}

/** A kind of project, what breaks in it and what Repro leaves you with. */
export interface CaseSystem {
  title: string;
  problem: Copy;
  help: Copy;
  /** A measured result, with the place it comes from. */
  proof: Copy;
  link: LinkCopy;
}
