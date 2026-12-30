import { AltArrowDownIcon } from "@solar-icons/react/linear";
import type { ReactNode } from "react";

import type { Collection } from "@/types/content";
import { Container } from "@/components/ui/container";
import { ContentNav } from "./content-nav";

/** A sidebar of pages beside the page being read. */
export function ContentShell({
  collection,
  label,
  children,
}: {
  collection: Collection;
  /** For example "Docs", shown on small screens. */
  label: string;
  children: ReactNode;
}) {
  const nav = <ContentNav basePath={collection.basePath} home={collection.home} groups={collection.groups} />;
  return (
    <Container className="max-w-[72.5rem] lg:grid lg:grid-cols-[232px_minmax(0,1fr)] lg:gap-14">
      <aside className="sticky top-(--header-height) hidden h-[calc(100vh-var(--header-height))] transition-[top,height] duration-300 ease-out motion-reduce:transition-none header-hidden:top-0 header-hidden:h-screen overflow-y-auto scrollbar-subtle border-r border-border py-10 pr-6 lg:block">
        {nav}
      </aside>
      <div className="min-w-0 py-8 lg:py-12">
        <details className="mb-8 rounded-lg border border-border bg-panel lg:hidden">
          <summary className="flex cursor-pointer list-none items-center justify-between px-4 py-3 text-label text-ink [&::-webkit-details-marker]:hidden">
            {label} menu
            <AltArrowDownIcon size={16} aria-hidden />
          </summary>
          <div className="border-t border-border px-1 py-4">{nav}</div>
        </details>
        {children}
      </div>
    </Container>
  );
}
