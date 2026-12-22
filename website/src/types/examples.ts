/** The measured reduction of one example project. */
export interface ExampleResult {
  name: string;
  kind: string;
  command: string;
  before: { files: number; lines: number };
  after: { files: number; lines: number };
  /** Rounded wall-clock time for the whole reduction. */
  seconds: number;
  /** Dependencies removed from package.json. */
  removed: string[];
  note?: string;
}
