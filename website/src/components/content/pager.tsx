import { AltArrowLeftIcon, AltArrowRightIcon } from "@solar-icons/react/linear";
import Link from "next/link";
import type { ReactNode } from "react";

import { hrefFor, neighbours } from "@/lib/content";
import type { Collection } from "@/types/content";
import { cn } from "@/lib/cn";
import { contentLabels } from "@/data/ui";

/** Links to the pages before and after this one, as a minimal pagination row. */
export function Pager({ collection, slug }: { collection: Collection; slug: string }) {
  const { previous, next } = neighbours(collection, slug);
  if (!previous && !next) return null;
  return (
    <nav
      aria-label={contentLabels.pager}
      className="mt-14 flex items-center justify-between gap-6 border-t border-border pt-6"
    >
      {previous ? (
        <PagerLink
          href={hrefFor(collection, previous)}
          label={contentLabels.previous}
          title={previous.title}
          direction="previous"
        >
          <AltArrowLeftIcon size={16} aria-hidden />
        </PagerLink>
      ) : (
        <span />
      )}
      {next && (
        <PagerLink
          href={hrefFor(collection, next)}
          label={contentLabels.next}
          title={next.title}
          direction="next"
        >
          <AltArrowRightIcon size={16} aria-hidden />
        </PagerLink>
      )}
    </nav>
  );
}

function PagerLink({
  href,
  label,
  title,
  direction,
  children,
}: {
  href: string;
  label: string;
  title: string;
  direction: "previous" | "next";
  children: ReactNode;
}) {
  const next = direction === "next";
  return (
    <Link
      href={href}
      className={cn("group flex min-w-0 items-center gap-3", next && "flex-row-reverse text-right")}
    >
      <span
        className={cn(
          "flex size-9 flex-none items-center justify-center rounded-full border border-border bg-white text-muted transition-[color,background-color,border-color,transform] duration-150",
          "group-hover:border-ink group-hover:bg-ink group-hover:text-white",
          next ? "group-hover:translate-x-0.5" : "group-hover:-translate-x-0.5",
        )}
      >
        {children}
      </span>
      <span className="min-w-0">
        <span className="block text-label-sm text-subtle">{label}</span>
        <span className="block truncate text-label text-ink">{title}</span>
      </span>
    </Link>
  );
}
