import Link from "next/link";
import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

interface CardProps {
  title: string;
  description: string;
  icon?: ReactNode;
  /** A label above the title, such as a badge. */
  eyebrow?: ReactNode;
  /** Makes the whole card a link. */
  href?: string;
  children?: ReactNode;
  className?: string;
}

const frame = "flex flex-col gap-3 rounded-lg border border-border bg-panel p-6";

export function Card({ title, description, icon, eyebrow, href, children, className }: CardProps) {
  const body = (
    <>
      {icon && (
        <span className="flex size-9 items-center justify-center rounded-md bg-accent-soft text-accent-ink">
          {icon}
        </span>
      )}
      {eyebrow}
      <h3 className="text-label-lg text-ink">{title}</h3>
      <p className="text-body-sm text-muted">{description}</p>
      {children}
    </>
  );
  if (href) {
    return (
      <Link href={href} className={cn(frame, "transition-colors hover:border-ink", className)}>
        {body}
      </Link>
    );
  }
  return <div className={cn(frame, className)}>{body}</div>;
}
