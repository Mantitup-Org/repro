import type { SectionCopy } from "@/types/copy";
import type { Tool } from "@/types/tools";

export const toolsSection = {
  eyebrow: "Free tools",
  title: "From failure to bug report.",
  intro: "Try these commands in your project. Select a tool for setup instructions and more examples.",
} satisfies SectionCopy;

export const tools: Tool[] = [
  {
    id: "bisect",
    href: "/docs/bisect",
    title: "Regression Finder",
    description: "If the Python test for weekly discounts passed 20 commits ago, find the commit that broke it. Your working tree stays in place.",
    command: 'repro bisect . --good HEAD~20 --test "a_week_is_cheaper"',
  },
  {
    id: "dependencies",
    href: "/docs/dependency-detective",
    title: "Dependency Detective",
    description: "Compare dependencies with the previous commit. Roll back one direct npm package at a time to see which version restores the build.",
    command: 'repro dependencies . --from HEAD~1 --build "npm run build"',
  },
  {
    id: "issue",
    href: "/docs/issue",
    title: "GitHub issue export",
    description: "Save replay steps, tool versions and the error message to issue.md. Review the draft before posting it to GitHub.",
    command: "repro issue ../orders-repro > issue.md",
  },
  {
    id: "mcp",
    href: "/docs/mcp",
    title: "MCP server",
    description: "Give your coding agent access to a trusted project. It can scan for failures and reduce the one you choose.",
    command: "repro mcp ./my-app",
  },
];
