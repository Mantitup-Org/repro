/** A way to install Repro. */
export interface InstallMethod {
  id: string;
  title: string;
  description: string;
  /** `false` shows the method as planned. */
  available: boolean;
  commands: string[];
}
