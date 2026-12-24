import Link from "next/link";

import { header } from "@/data/layout";

export function Logo() {
  return (
    <Link
      href="/"
      aria-label={header.logoLabel}
      className="inline-flex h-11 items-center rounded-md pb-1.5 font-sans text-[30px] leading-none font-[800] tracking-[-0.06em] text-ink md:text-[32px]"
    >
      {header.wordmark}<span className="text-accent">.</span>
    </Link>
  );
}
