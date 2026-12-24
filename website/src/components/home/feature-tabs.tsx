"use client";

import type { BugIcon } from "@solar-icons/react/linear";
import { useInView } from "framer-motion";
import { type FocusEvent, type KeyboardEvent, type ReactNode, useEffect, useId, useRef, useState } from "react";

import { Reveal } from "@/components/motion/reveal";
import { Container } from "@/components/ui/container";
import { RichText } from "@/components/ui/rich-text";
import { SectionIntro } from "@/components/ui/section-heading";
import { cn } from "@/lib/cn";
import type { SectionCopy } from "@/types/copy";

const rotationMs = 7000;
const steps: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: 1, ArrowUp: -1 };

interface Feature<Id extends string> {
  id: Id;
  title: string;
  option?: string;
}

interface FeatureTabsProps<Id extends string, T extends Feature<Id>> {
  anchor: string;
  section: SectionCopy & { tabsLabel: string; pause: string; play: string };
  items: readonly T[];
  icons: Record<Id, typeof BugIcon>;
  children: (item: T) => ReactNode;
}

/** Shared selection, keyboard navigation and autoplay for both homepage previews. */
export function useFeatureTabs(count: number) {
  const id = useId();
  const panel = useRef<HTMLDivElement>(null);
  const progress = useRef<SVGCircleElement>(null);
  const inView = useInView(panel, { margin: "-80px 0px" });
  const [selection, setSelection] = useState({ index: 0 });
  const selected = selection.index;
  const [playing, setPlaying] = useState(true);
  const [pageVisible, setPageVisible] = useState(false);
  const [reading, setReading] = useState(false);
  const running = playing && inView && pageVisible && !reading;

  useEffect(() => {
    const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
    const updateMotion = () => setPlaying(!preference.matches);
    const updateVisibility = () => setPageVisible(!document.hidden);
    updateMotion();
    updateVisibility();
    preference.addEventListener("change", updateMotion);
    document.addEventListener("visibilitychange", updateVisibility);
    return () => {
      preference.removeEventListener("change", updateMotion);
      document.removeEventListener("visibilitychange", updateVisibility);
    };
  }, []);

  // A new selection restarts the countdown, even when the current tab is tapped again.
  useEffect(() => {
    if (!running) return;
    const ring = progress.current?.animate(
      [{ strokeDashoffset: "100" }, { strokeDashoffset: "0" }],
      { duration: rotationMs, fill: "forwards" },
    );
    const timer = window.setTimeout(() => {
      setSelection({ index: (selection.index + 1) % count });
    }, rotationMs);
    return () => {
      window.clearTimeout(timer);
      ring?.cancel();
    };
  }, [running, selection, count]);

  function getTabProps(index: number) {
    return {
      role: "tab",
      id: `${id}-tab-${index}`,
      "aria-selected": selected === index,
      "aria-controls": `${id}-panel`,
      tabIndex: selected === index ? 0 : -1,
      onClick: () => setSelection({ index }),
      onKeyDown: (event: KeyboardEvent<HTMLButtonElement>) => {
        const step = steps[event.key];
        if (!step && event.key !== "Home" && event.key !== "End") return;
        event.preventDefault();
        const next = event.key === "Home" ? 0 : event.key === "End" ? count - 1
          : (selected + (step ?? 0) + count) % count;
        setReading(true);
        setSelection({ index: next });
        document.getElementById(`${id}-tab-${next}`)?.focus();
      },
    };
  }

  return {
    id,
    selected,
    getTabProps,
    tabListProps: {
      role: "tablist",
      onFocus: (event: FocusEvent<HTMLDivElement>) => setReading(event.target.matches(":focus-visible")),
      onBlur: () => setReading(false),
      onPointerDown: () => setReading(false),
    },
    panelProps: {
      ref: panel,
      role: "tabpanel",
      onFocus: () => setReading(true),
      onBlur: () => setReading(false),
      id: `${id}-panel`,
      "aria-labelledby": `${id}-tab-${selected}`,
      tabIndex: 0,
    },
    autoplay: {
      playing,
      progress,
      panelId: `${id}-panel`,
      toggle: () => setPlaying((enabled) => !enabled),
    },
  };
}

export function AutoplayControl({ autoplay, section, className }: {
  autoplay: ReturnType<typeof useFeatureTabs>["autoplay"];
  section: { pause: string; play: string };
  className?: string;
}) {
  const { playing, progress, panelId, toggle } = autoplay;
  return (
    <button
      type="button"
      aria-controls={panelId}
      onClick={toggle}
      className={cn("flex min-h-12 items-center gap-2.5 text-label text-muted transition-colors hover:text-ink", className)}
    >
      <svg viewBox="0 0 36 36" className="size-6" fill="none" aria-hidden>
        <circle cx="18" cy="18" r="16" className="stroke-border-strong" strokeWidth="2" />
        <circle
          ref={progress}
          cx="18" cy="18" r="16" pathLength="100"
          strokeDasharray="100" strokeDashoffset="100"
          transform="rotate(-90 18 18)"
          className="stroke-accent" strokeWidth="3"
        />
        <path fill="currentColor" d={playing ? "M12 11h4v14h-4zM20 11h4v14h-4z" : "M14 10l12 8-12 8z"} />
      </svg>
      {playing ? section.pause : section.play}
    </button>
  );
}

/** Show a selectable list of examples and the active example's details. */
export function FeatureTabs<Id extends string, T extends Feature<Id>>({
  anchor, section, items, icons, children,
}: FeatureTabsProps<Id, T>) {
  const { id, selected, getTabProps, tabListProps, panelProps, autoplay } = useFeatureTabs(items.length);

  return (
    <section id={anchor} aria-labelledby={`${id}-title`} className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro id={`${id}-title`} eyebrow={section.eyebrow} title={section.title}>
            <RichText text={section.intro} />
          </SectionIntro>
        </Reveal>

        <Reveal delay={0.1} className="mt-12 grid overflow-hidden rounded-xl border border-border bg-panel sm:grid-cols-[218px_minmax(0,1fr)] xl:grid-cols-[246px_minmax(0,1fr)]">
          <div className="flex flex-col border-b border-border bg-surface sm:border-r sm:border-b-0 dark:bg-terminal/50">
            <div
              {...tabListProps}
              aria-label={section.tabsLabel}
              aria-orientation="vertical"
              className="relative grid flex-1 auto-rows-fr divide-y divide-border"
            >
              <span
                aria-hidden
                className="pointer-events-none absolute top-0 left-0 z-10 w-[3px] border-none bg-accent transition-transform duration-300 ease-out"
                style={{ height: `${100 / items.length}%`, transform: `translateY(${selected * 100}%)` }}
              />
              {items.map((item, index) => {
                const Icon: typeof BugIcon = icons[item.id];
                const active = index === selected;
                return (
                  <button
                    key={item.id}
                    type="button"
                    {...getTabProps(index)}
                    className={cn(
                      "relative flex items-center gap-3 px-4 py-3 text-left transition-colors duration-300 ease-out focus-visible:-outline-offset-4 sm:py-5 xl:gap-4 xl:px-6",
                      active ? "bg-panel text-ink dark:bg-accent/10" : "text-muted hover:bg-panel/60 hover:text-ink dark:hover:bg-surface",
                    )}
                  >
                    <Icon size={22} aria-hidden className={cn("transition-colors duration-300 ease-out", active && "text-accent-ink")} />
                    <span className="flex flex-1 items-center justify-between gap-1 sm:flex-col sm:items-start">
                      <span className="text-label sm:text-label-lg">{item.title}</span>
                      {item.option && (
                        <span aria-hidden className={cn("font-mono text-code transition-colors duration-300 ease-out", active ? "text-accent-ink" : "text-muted")}>
                          {item.option.split(" ")[0]}
                        </span>
                      )}
                    </span>
                  </button>
                );
              })}
            </div>
            <AutoplayControl
              autoplay={autoplay}
              section={section}
              className="justify-center border-t border-border px-4 focus-visible:-outline-offset-4 sm:justify-start xl:px-6"
            />
          </div>
          <div {...panelProps} className="min-w-0">
            {children(items[selected])}
          </div>
        </Reveal>
      </Container>
    </section>
  );
}
