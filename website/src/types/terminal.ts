/** How a line of terminal output is colored. */
export type TerminalTone = "plain" | "muted" | "ok" | "accent" | "error" | "strong";

export interface TerminalLine {
  tone: TerminalTone;
  text: string;
}
