import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

const tones = {
  accent: "bg-accent-soft text-accent-ink",
  neutral: "bg-white text-muted ring-1 ring-inset ring-border",
};

/** A small pill label. */
export function Badge({
  tone = "neutral",
  children,
  className,
}: {
  tone?: keyof typeof tones;
  children: ReactNode;
  className?: string;
}) {
  return (
    <span
      className={cn(
        "inline-flex h-6 items-center gap-1 whitespace-nowrap rounded-full px-2.5 text-label-sm",
        tones[tone],
        className,
      )}
    >
      {children}
    </span>
  );
}
