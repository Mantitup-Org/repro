import { DangerTriangleIcon, InfoCircleIcon, LightbulbIcon } from "@solar-icons/react/linear";
import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

const types = {
  note: { icon: InfoCircleIcon, box: "border-border bg-panel", tint: "text-muted" },
  tip: { icon: LightbulbIcon, box: "border-accent-line bg-accent-soft", tint: "text-accent-ink" },
  warning: { icon: DangerTriangleIcon, box: "border-warning-line bg-warning-soft", tint: "text-warning-ink" },
};

/** A short note set apart from the text. */
export function Callout({
  type = "note",
  title,
  children,
}: {
  type?: keyof typeof types;
  title?: string;
  children: ReactNode;
}) {
  const { icon: Icon, box, tint } = types[type];
  return (
    <aside className={cn("not-prose my-6 flex gap-3 rounded-lg border p-4 text-body-sm", box)}>
      <Icon size={18} className={cn("mt-px flex-none", tint)} aria-hidden />
      <div className="space-y-1 text-ink-soft [&_a]:text-ink [&_a]:underline [&_a]:underline-offset-4 [&_code]:font-mono [&_code]:text-ink">
        {title && <p className="text-label text-ink">{title}</p>}
        {children}
      </div>
    </aside>
  );
}
