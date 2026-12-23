/** One local command shown on the home page. */
export interface Tool {
  id: "bisect" | "dependencies" | "issue" | "mcp";
  title: string;
  description: string;
  href: string;
  command: string;
}
