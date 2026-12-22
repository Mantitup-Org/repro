/** One file of an exported reproduction. */
export interface OutputFile {
  path: string;
  /** Lines in the original project, for files that were reduced. */
  before?: number;
  lines: string[];
}

/** The folder a scan writes, and the reproduction shown inside it. */
export interface OutputFolder {
  root: string;
  name: string;
  /** Another reproduction from the same scan, shown closed. */
  other: { name: string; files: number };
}

/** A point about the export, tied to the lines of a file that show it. */
export interface OutputPoint {
  title: string;
  body: string;
  file: string;
  /** Line numbers to highlight, counted from 1. */
  highlight: number[];
}
