"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

import type { ContentGroup } from "@/types/content";
import { cn } from "@/lib/cn";
import { contentLabels } from "@/data/ui";

/** The sidebar list of one collection. The first page is also its home. */
export function ContentNav({ basePath, groups }: { basePath: string; groups: ContentGroup[] }) {
  const pathname = usePathname();
  const first = groups[0]?.items[0]?.slug;
  return (
    <nav aria-label={contentLabels.pages} className="space-y-7">
      {groups.map((group) => (
        <div key={group.title}>
          <h2 className="mb-2 px-3 font-mono text-code font-normal uppercase text-muted">
            {group.title}
          </h2>
          <ul className="space-y-px">
            {group.items.map((item) => {
              const href = `${basePath}/${item.slug}`;
              const active = pathname === href || (pathname === basePath && item.slug === first);
              return (
                <li key={item.slug}>
                  <Link
                    href={href}
                    onClick={(event) => {
                      const menu = event.currentTarget.closest("details");
                      if (menu) menu.open = false;
                    }}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "block rounded-md px-3 py-1.5 text-label transition-colors",
                      active
                        ? "bg-panel text-ink ring-1 ring-inset ring-border dark:bg-accent-soft dark:text-accent-ink dark:ring-accent-line"
                        : "font-normal text-muted hover:text-ink dark:hover:bg-panel",
                    )}
                  >
                    {item.title}
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </nav>
  );
}
