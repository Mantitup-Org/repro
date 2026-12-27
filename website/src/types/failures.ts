/** A kind of failure Repro can keep while it shrinks a project. */
export interface FailureKind {
  id: "diagnostic" | "run" | "python" | "test" | "build";
  title: string;
  option: string;
  description: string;
  href: string;
  /** The example project, by its name in `exampleResults`. */
  example: string;
  command: string;
  /** The failure as the example project prints it. */
  output: string;
}
