import { ArrowRightIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import type { LinkCopy } from "@/types/copy";

/** A small link with an arrow that moves when pointed at. */
export function ArrowLink({ label, href }: LinkCopy) {
  return (
    <Link href={href} className="group inline-flex min-h-11 items-center gap-1.5 text-label text-ink hover:text-accent-ink">
      {label}
      <ArrowRightIcon size={16} aria-hidden className="transition-transform motion-safe:group-hover:translate-x-1" />
    </Link>
  );
}
