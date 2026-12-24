"use client";

import { MonitorIcon, MoonIcon, Sun2Icon } from "@solar-icons/react/linear";
import { useSyncExternalStore } from "react";

import { themeLabels } from "@/data/ui";
import { fill } from "@/lib/format";
import { applyPreference, nextPreference, readPreference, subscribeToPreference } from "@/lib/theme";
import { cn } from "@/lib/cn";

/** The server cannot know the choice, so it renders the default. */
const getServerSnapshot = () => "system" as const;

/**
 * One button that steps through System, Light and Dark. Its icon shows the
 * current choice. The icon is picked by CSS from the attribute the head
 * script puts on <html>, so it is right before React loads.
 */
export function ThemeToggle({ className }: { className?: string }) {
  const current = useSyncExternalStore(subscribeToPreference, readPreference, getServerSnapshot);
  const next = nextPreference(current);
  const label = fill(themeLabels.button, {
    group: themeLabels.group,
    current: themeLabels[current],
    next: themeLabels[next],
  });

  return (
    <button
      type="button"
      onClick={() => applyPreference(next)}
      aria-label={label}
      title={label}
      className={cn(
        "flex size-9 items-center justify-center rounded-full text-muted transition-colors hover:bg-surface hover:text-ink",
        "dark:bg-surface dark:text-accent-ink dark:hover:bg-surface-strong",
        className,
      )}
    >
      <Sun2Icon size={18} aria-hidden className="hidden [[data-theme-preference=light]_&]:block" />
      <MoonIcon size={18} aria-hidden className="hidden [[data-theme-preference=dark]_&]:block" />
      <MonitorIcon
        size={18}
        aria-hidden
        className="block [[data-theme-preference=dark]_&]:hidden [[data-theme-preference=light]_&]:hidden"
      />
    </button>
  );
}
