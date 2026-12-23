"use client";

import { usePathname } from "next/navigation";
import type { ReactNode } from "react";

/** Leaves out a link on the page it leads to. */
export function HideOnPage({ href, children }: { href: string; children: ReactNode }) {
  const pathname = usePathname().replace(/(.)\/$/, "$1");
  return pathname === href ? null : children;
}
