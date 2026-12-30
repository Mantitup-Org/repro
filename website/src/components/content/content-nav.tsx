"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

import type { Collection } from "@/types/content";
import { canonicalFor } from "@/lib/content";
import { cn } from "@/lib/cn";
import { contentLabels } from "@/data/ui";

/** Link to the preferred URL while keeping old bookmarks highlighted. */
export function ContentNav({ basePath, home, groups }: Omit<Collection, "load">) {
  const pathname = usePathname();
  return (
    <nav aria-label={contentLabels.pages} className="space-y-7">
      {groups.map((group) => (
        <div key={group.title}>
          <h2 className="mb-2 px-3 font-mono text-code font-normal uppercase text-muted">
            {group.title}
          </h2>
          <ul className="space-y-px">
            {group.items.map((item) => {
              const href = canonicalFor({ basePath, home }, item);
              const active = pathname === href || pathname === `${basePath}/${item.slug}`;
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
