import { MagnifierBugIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { header } from "@/data/layout";

export function Logo() {
  return (
    <Link href="/" className="flex items-center gap-2" aria-label={header.logoLabel}>
      <span className="flex size-6 items-center justify-center rounded-md bg-accent text-on-accent">
        <MagnifierBugIcon size={15} aria-hidden />
      </span>
      <span className="text-label-lg font-semibold text-ink">{header.wordmark}</span>
    </Link>
  );
}
