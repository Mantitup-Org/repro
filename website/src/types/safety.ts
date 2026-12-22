export interface SafetyPoint {
  /** Picks the illustration. */
  id: "copy" | "secrets" | "local";
  title: string;
  description: string;
}
