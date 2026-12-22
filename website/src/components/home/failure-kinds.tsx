"use client";

import {
  ArrowRightIcon,
  BugIcon,
  CheckCircleIcon,
  CodeFileIcon,
  LayersIcon,
  TestTubeIcon,
} from "@solar-icons/react/linear";
import { AnimatePresence, motion } from "framer-motion";
import Link from "next/link";
import { useId, useState } from "react";

import { exampleResults } from "@/data/examples";
import { failureKinds, failuresSection } from "@/data/failures";
import { units, words } from "@/data/ui";
import { RichText } from "@/components/ui/rich-text";
import type { FailureKind } from "@/types/failures";
import { Container } from "@/components/ui/container";
import { CopyButton } from "@/components/ui/copy-button";
import { SectionIntro } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";
import { cn } from "@/lib/cn";
import { count, fill, formatTime } from "@/lib/format";
import { ease } from "@/lib/motion";

const icons: Record<FailureKind["id"], typeof BugIcon> = {
  diagnostic: CodeFileIcon,
  run: BugIcon,
  test: TestTubeIcon,
  build: LayersIcon,
};

/** The four kinds of failure as tabs, each with its real example. */
export function FailureKinds() {
  const [selected, setSelected] = useState(0);
  const id = useId();
  const kind = failureKinds[selected];

  return (
    <section className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro eyebrow={failuresSection.eyebrow} title={failuresSection.title}>
            <RichText text={failuresSection.intro} />
          </SectionIntro>
        </Reveal>

        <Reveal delay={0.1} className="mt-14 grid gap-6 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] lg:gap-10">
          <div role="tablist" aria-label={failuresSection.tabsLabel} aria-orientation="vertical" className="flex flex-col gap-1.5">
            {failureKinds.map((item, index) => {
              const Icon = icons[item.id];
              const active = index === selected;
              return (
                <button
                  key={item.id}
                  type="button"
                  role="tab"
                  id={`${id}-tab-${index}`}
                  aria-selected={active}
                  aria-controls={`${id}-panel`}
                  tabIndex={active ? 0 : -1}
                  onClick={() => setSelected(index)}
                  onKeyDown={(event) => {
                    const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
                    if (!step) return;
                    event.preventDefault();
                    const next = (selected + step + failureKinds.length) % failureKinds.length;
                    setSelected(next);
                    document.getElementById(`${id}-tab-${next}`)?.focus();
                  }}
                  className="group relative flex gap-4 rounded-xl p-5 text-left transition-colors hover:bg-panel/50"
                >
                  {active && (
                    <motion.span
                      layoutId={`${id}-highlight`}
                      transition={{ duration: 0.4, ease }}
                      className="absolute inset-0 rounded-xl border border-border bg-panel"
                    />
                  )}
                  <span
                    className={cn(
                      "relative flex size-12 flex-none items-center justify-center rounded-lg transition-colors duration-300",
                      active ? "bg-accent text-on-accent" : "border border-border bg-panel text-muted group-hover:text-ink",
                    )}
                  >
                    <Icon size={24} aria-hidden />
                  </span>
                  <span className="relative min-w-0">
                    <span
                      className={cn(
                        "block font-display text-[19px] font-medium transition-colors duration-300",
                        active ? "text-ink" : "text-muted group-hover:text-ink",
                      )}
                    >
                      {item.title}
                    </span>
                    <span className="mt-1 block text-body-sm text-muted">{item.description}</span>
                  </span>
                </button>
              );
            })}
          </div>

          <div
            role="tabpanel"
            id={`${id}-panel`}
            aria-labelledby={`${id}-tab-${selected}`}
            className="relative min-h-[460px] overflow-hidden rounded-xl border border-border bg-panel"
          >
            <AnimatePresence mode="wait" initial={false}>
              <motion.div
                key={kind.id}
                initial={{ opacity: 0, y: 14 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -10 }}
                transition={{ duration: 0.3, ease }}
                className="flex h-full flex-col"
              >
                <Example kind={kind} />
              </motion.div>
            </AnimatePresence>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}

function Example({ kind }: { kind: FailureKind }) {
  const result = exampleResults.find((item) => item.name === kind.example);
  return (
    <>
      <div className="bg-terminal">
        <div className="flex h-10 items-center justify-between border-b border-terminal-line pl-5 pr-2">
          <span className="font-mono text-code uppercase text-terminal-muted">
            {fill(failuresSection.folder, { name: kind.example })}
          </span>
          <CopyButton text={kind.command} tone="dark" />
        </div>
        <pre className="whitespace-pre-wrap break-words px-5 py-4 font-mono text-[13px] leading-[1.7]">
          <span className="text-accent">$ </span>
          <span className="text-white">{kind.command}</span>
          {"\n\n"}
          <span className="text-terminal-error">{kind.output}</span>
        </pre>
      </div>

      <div className="grid flex-1 gap-6 p-6 sm:grid-cols-2 sm:p-8">
        <div>
          <p className="font-mono text-code uppercase text-muted">{failuresSection.keeps}</p>
          <ul className="mt-4 space-y-3">
            {kind.keeps.map((keep) => (
              <li key={keep} className="flex gap-2.5 text-ink-soft">
                <CheckCircleIcon size={18} className="mt-0.5 flex-none text-accent-ink" aria-hidden />
                {keep}
              </li>
            ))}
          </ul>
        </div>
        {result && (
          <div>
            <p className="font-mono text-code uppercase text-muted">{failuresSection.measured}</p>
            <div className="mt-4 flex items-end gap-4">
              <Size label={words.before} files={result.before.files} lines={result.before.lines} />
              <ArrowRightIcon size={20} className="mb-2 flex-none text-subtle" aria-hidden />
              <Size label={words.after} files={result.after.files} lines={result.after.lines} strong />
            </div>
            <p className="mt-3 text-body-sm text-muted">
              {result.note
                ? fill(failuresSection.tookWithNote, {
                    time: formatTime(result.seconds),
                    note: result.note[0].toUpperCase() + result.note.slice(1),
                  })
                : fill(failuresSection.took, { time: formatTime(result.seconds) })}
            </p>
          </div>
        )}
      </div>

      <div className="flex items-center justify-between border-t border-border px-6 py-4 sm:px-8">
        <code className="font-mono text-code text-muted">{kind.option}</code>
        <Link
          href={kind.href}
          className="inline-flex items-center gap-1.5 text-label text-ink hover:text-accent-ink"
        >
          {failuresSection.docs} <ArrowRightIcon size={16} aria-hidden />
        </Link>
      </div>
    </>
  );
}

function Size({ label, files, lines, strong }: { label: string; files: number; lines: number; strong?: boolean }) {
  return (
    <div>
      <p className="text-label-sm text-subtle">{label}</p>
      <p className={cn("font-display text-[28px] font-semibold leading-tight", strong ? "text-ink" : "text-subtle")}>
        {lines}
        <span className="ml-1 font-sans text-body-sm font-normal text-muted">{units.line[1]}</span>
      </p>
      <p className="text-body-sm text-muted">
        {count(files, units.file)}
      </p>
    </div>
  );
}
