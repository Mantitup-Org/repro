import Link from "next/link";
import type { ComponentPropsWithoutRef, ReactNode } from "react";

import { cn } from "@/lib/cn";

type Variant = "primary" | "secondary" | "ghost";
type Size = "md" | "sm";

const base =
  "inline-flex items-center justify-center gap-1.5 whitespace-nowrap rounded-full transition-colors";

const variants: Record<Variant, string> = {
  primary: "border border-accent bg-accent text-on-accent hover:border-accent-hover hover:bg-accent-hover",
  secondary: "border border-border-strong bg-panel text-ink hover:border-ink dark:not-disabled:hover:bg-surface dark:not-disabled:hover:border-accent-line",
  ghost: "text-muted hover:bg-panel hover:text-ink",
};

const sizes: Record<Size, string> = {
  md: "h-10 px-4 text-label-lg",
  sm: "h-8 px-3 text-label",
};

export function buttonClasses(variant: Variant = "primary", size: Size = "md", className?: string) {
  return cn(base, variants[variant], sizes[size], className);
}

interface Common {
  variant?: Variant;
  size?: Size;
  icon?: ReactNode;
  /** An icon after the label, such as an arrow. */
  trailingIcon?: ReactNode;
  children: ReactNode;
  className?: string;
}

export function Button({
  variant,
  size,
  icon,
  trailingIcon,
  children,
  className,
  ...props
}: Common & Omit<ComponentPropsWithoutRef<"button">, keyof Common>) {
  return (
    <button className={buttonClasses(variant, size, className)} {...props}>
      {icon}
      <span>{children}</span>
      {trailingIcon}
    </button>
  );
}

/** A link that looks like a button. External links open in a new tab. */
export function ButtonLink({
  variant,
  size,
  icon,
  trailingIcon,
  children,
  className,
  href,
  external,
}: Common & { href: string; external?: boolean }) {
  const classes = buttonClasses(variant, size, className);
  const content = (
    <>
      {icon}
      <span>{children}</span>
      {trailingIcon}
    </>
  );
  return external ? (
    <a className={classes} href={href} target="_blank" rel="noreferrer">
      {content}
    </a>
  ) : (
    <Link className={classes} href={href}>
      {content}
    </Link>
  );
}
