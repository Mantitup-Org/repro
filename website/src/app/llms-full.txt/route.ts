import { readFileSync } from "node:fs";
import { join } from "node:path";

import { site } from "@/config/site";
import { docsCollection, guidesCollection } from "@/lib/collections";
import { allItems, canonicalFor } from "@/lib/content";
import { markdownOf } from "@/lib/markdown";

export const dynamic = "force-static";

/** Every doc and guide as one Markdown file, for coding agents. `llms.txt` is the short version. */
export function GET() {
  const pages = [docsCollection, guidesCollection].flatMap((collection) =>
    allItems(collection).map((item) => {
      const file = join(process.cwd(), "src/content", collection.basePath, `${item.slug}.mdx`);
      return [
        `# ${item.title}`,
        `Source: ${new URL(canonicalFor(collection, item), site.url)}`,
        item.description,
        markdownOf(readFileSync(file, "utf8")),
      ].join("\n\n");
    }),
  );
  return new Response([`# ${site.name}: all docs and guides`, `> ${site.description}`, ...pages].join("\n\n") + "\n", {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
