export interface ProcessStep {
  title: string;
  /** One short line under the step's number. */
  line: string;
  body: string;
}

export interface ProcessFile {
  path: string;
  lines: number;
  /** The file the error is reported in. */
  failing?: boolean;
}

/** One candidate and what Repro decided about it. */
export interface ProcessCheck {
  change: string;
  result: string;
  kept: boolean;
}

export interface ProcessResult {
  folder: string;
  file: string;
  lines: number;
  removed: string[];
}
