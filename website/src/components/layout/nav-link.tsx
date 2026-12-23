"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

/** Whether `pathname` is `href` or a page below it. */
export function isActive(pathname: string, href: string) {
  return pathname === href || (href !== "/" && pathname.startsWith(`${href}/`));
}

/** A link that shows when it leads to the current section. */
export function NavLink({
  href,
  children,
  className,
  activeClassName,
  outside,
}: {
  href: string;
  children: ReactNode;
  className?: string;
  activeClassName?: string;
  outside?: boolean;
}) {
  const active = isActive(usePathname(), href);
  // Another Worker serves this page, so let the browser load it.
  if (outside) {
    return (
      <a href={href} className={className}>
        {children}
      </a>
    );
  }
  return (
    <Link
      href={href}
      aria-current={active ? "page" : undefined}
      className={cn(className, active && activeClassName)}
    >
      {children}
    </Link>
  );
}
