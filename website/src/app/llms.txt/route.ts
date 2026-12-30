import { docs } from "@/config/docs";
import { guides } from "@/config/guides";
import { site } from "@/config/site";
import { docsCollection, guidesCollection } from "@/lib/collections";
import { canonicalFor } from "@/lib/content";
import { pageAt } from "@/lib/pages";
import type { Collection, ContentGroup } from "@/types/content";

export const dynamic = "force-static";

const link = (title: string, path: string) =>
  `- [${title}](${new URL(path, site.url)}): ${pageAt(path).description}`;

const section = (collection: Collection, title: string, { items }: ContentGroup) =>
  `## ${title}\n\n${items.map((item) => link(item.title, canonicalFor(collection, item))).join("\n")}`;

/** A map of the docs for coding agents: https://llmstxt.org */
export function GET() {
  const body = [
    `# ${site.name}`,
    `> ${site.description}`,
    `Install it with \`npm install --global @mantitup/repro\`, or run it once with \`npx @mantitup/repro scan .\`. It runs on your computer and reduces a copy of your project. Source: ${site.repository}`,
    `If you are a coding agent, start with the [skill](https://raw.githubusercontent.com/Mantitup-Org/repro/main/agents/skills/repro/SKILL.md). It has the flags, exit codes and time limits.`,
    `All of these pages in one file: ${new URL("/llms-full.txt", site.url)}`,
    ...docs.map((group) => section(docsCollection, group.title, group)),
    ...guides.map((group) => section(guidesCollection, `Guides: ${group.title}`, group)),
    `## Optional\n\n${[["Install", "/install"], ["Pricing", "/pricing"], ["Case study", "/case-study"], ["Paper", "/case-study/paper"]].map(([title, path]) => link(title, path)).join("\n")}`,
  ].join("\n\n");
  return new Response(body + "\n", { headers: { "Content-Type": "text/plain; charset=utf-8" } });
}
