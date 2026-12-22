/** One point, as a rewritten example and as a reduced one. */
export interface WhyRow {
  /** What the row compares, such as "The failure". */
  topic: string;
  rewritten: string;
  reduced: string;
}

export interface WhyColumn {
  key: "rewritten" | "reduced";
  title: string;
  caption: string;
}
