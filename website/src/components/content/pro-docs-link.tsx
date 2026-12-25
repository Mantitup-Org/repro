"use client";

import { ArrowRightIcon } from "@solar-icons/react/linear";
import { usePro } from "@/components/layout/plan";
import { workspaceTools } from "@/data/workspace";

const guides = [{ slug: "pro", title: "Sharing and teams" }, ...workspaceTools];

// The private app handles these requests, so use full-page links.
export function ProDocsNav() {
  if (!usePro()) return null;
  return (
    <div>
      <h2 className="mb-2 px-3 font-mono text-code font-normal uppercase text-muted">Repro Pro</h2>
      <ul className="space-y-px">
        {guides.map(({ slug, title }) => (
          <li key={slug}>
            <a href={`/docs/${slug}`} className="block rounded-md px-3 py-1.5 text-label font-normal text-muted transition-colors hover:text-ink dark:hover:bg-panel">
              {title}
            </a>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function ProDocsLink({ slug, title }: { slug: string; title: string }) {
  if (!usePro()) return null;
  return (
    <a href={`/docs/${slug}`} aria-label={`Read the ${title} guide`} className="group mt-3 inline-flex min-h-11 items-center gap-2 text-label hover:text-accent-ink">
      Read the guide
      <ArrowRightIcon size={16} aria-hidden className="transition-transform motion-safe:group-hover:translate-x-1" />
    </a>
  );
}
