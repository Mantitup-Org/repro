import { PenIcon } from "@solar-icons/react/linear";
import { notFound } from "next/navigation";

import { site } from "@/config/site";
import { JsonLd } from "@/components/seo/json-ld";
import { Eyebrow } from "@/components/ui/section-heading";
import { canonicalFor, findItem, groupOf } from "@/lib/content";
import { pageAt } from "@/lib/pages";
import { articleData, breadcrumbs } from "@/lib/seo";
import { docsCollection } from "@/lib/collections";
import type { Collection } from "@/types/content";
import { Pager } from "./pager";
import { contentLabels } from "@/data/ui";

/** Classes for MDX text. Code blocks and callouts opt out with not-prose. */
export const proseClasses = [
  "prose max-w-reading",
  "prose-headings:font-semibold",
  "prose-h2:mt-12 prose-h2:text-headline-mobile prose-h3:text-label-lg",
  "prose-a:font-medium prose-a:decoration-muted prose-a:underline-offset-4 hover:prose-a:decoration-ink",
  "dark:prose-a:text-accent-ink dark:prose-a:decoration-accent-line dark:hover:prose-a:decoration-accent",
  "prose-strong:font-semibold",
  "prose-code:rounded-sm prose-code:bg-panel prose-code:ring-1 prose-code:ring-inset prose-code:ring-border prose-code:px-1.5 prose-code:py-0.5 prose-code:font-mono prose-code:font-normal prose-code:text-[0.85em] prose-code:whitespace-normal prose-code:[overflow-wrap:anywhere]",
  "prose-code:before:content-none prose-code:after:content-none",
  "prose-li:my-1 prose-table:my-0 prose-table:text-body-sm prose-th:bg-surface prose-th:px-3 prose-th:font-medium prose-td:px-3",
].join(" ");

/** One page of a collection: its title, its MDX and links onward. */
export async function ContentPage({ collection, slug }: { collection: Collection; slug: string }) {
  const item = findItem(collection, slug);
  if (!item) notFound();
  const { default: Content } = await collection.load(slug);
  const source = `${site.repository}/blob/main/website/src/content${collection.basePath}/${slug}.mdx`;
  const page = pageAt(canonicalFor(collection, item));
  const index = { name: collection === docsCollection ? "Docs" : "Guides", path: collection.basePath };
  return (
    <article>
      <JsonLd
        data={[
          articleData(page, item.title),
          breadcrumbs(index, ...(page.path === index.path ? [] : [{ name: item.title, path: page.path }])),
        ]}
      />
      <header className="max-w-reading border-b border-border pb-8">
        <Eyebrow>{groupOf(collection, slug)?.title}</Eyebrow>
        <h1 className="mt-4 text-display-mobile sm:text-display">
          {item.title}
        </h1>
        <p className="mt-4 text-body-lg text-muted">{item.description}</p>
      </header>
      <div className={`${proseClasses} mt-8`}>
        <Content />
      </div>
      <a
        href={source}
        target="_blank"
        rel="noreferrer"
        className="mt-12 inline-flex items-center gap-2 text-label text-muted transition-colors hover:text-ink"
      >
        <PenIcon size={15} aria-hidden /> {contentLabels.edit}
      </a>
      <div className="max-w-reading">
        <Pager collection={collection} slug={slug} />
      </div>
    </article>
  );
}
