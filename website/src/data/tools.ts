import type { SectionCopy } from "@/types/copy";
import type { Tool } from "@/types/tools";

export const toolsSection = {
  eyebrow: "Free tools",
  title: "From failure to bug report.",
  intro: "Find the commit or package update that broke your build, then draft an issue. Run all four tools locally, without a Repro account.",
} satisfies SectionCopy;

export const tools: Tool[] = [
  {
    id: "bisect",
    href: "/docs/bisect",
    title: "Regression Finder",
    description: "Search Git history for the first failing commit while your working tree stays in place.",
    command: 'repro bisect . --good HEAD~20 --test "discount code"',
  },
  {
    id: "dependencies",
    href: "/docs/dependency-detective",
    title: "Dependency Detective",
    description: "Roll back direct npm dependencies one at a time to see which version gets your build passing again.",
    command: 'repro dependencies . --from HEAD~1 --build "npm run build"',
  },
  {
    id: "issue",
    href: "/docs/issue",
    title: "GitHub issue export",
    description: "Draft a GitHub issue with the steps to reproduce, tool versions and error message. Review it before posting.",
    command: "repro issue ../orders-repro > issue.md",
  },
  {
    id: "mcp",
    href: "/docs/mcp",
    title: "MCP server",
    description: "Connect your coding agent to a trusted project. Let it scan for failures and shrink the one you choose.",
    command: "repro mcp ./my-app",
  },
];
