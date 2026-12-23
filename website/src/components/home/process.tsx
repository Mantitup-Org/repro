"use client";

import {
  AltArrowDownIcon,
  BoxIcon,
  CheckIcon,
  CloseIcon,
  CodeFileIcon,
  DocumentTextIcon,
  FolderCodeIcon,
  ShieldCheckIcon,
} from "@solar-icons/react/linear";
import { AnimatePresence, motion, useMotionValueEvent, useScroll } from "framer-motion";
import { type ReactNode, useRef, useState } from "react";

import {
  processChecks,
  processError,
  processFiles,
  processResult,
  processSteps,
  processSection,
} from "@/data/process";
import { units } from "@/data/ui";
import { fill } from "@/lib/format";
import type { ProcessFile } from "@/types/process";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";
import { cn } from "@/lib/cn";
import { ease } from "@/lib/motion";

const clamp = (value: number) => Math.min(1, Math.max(0, value));

const totalFiles = processFiles.length;
const totalLines = processFiles.reduce((total, file) => total + file.lines, 0);

/** How much of the storefront is left at a point in the replay. */
function remaining(step: number, within: number) {
  const removable = totalFiles - 1;
  const removed = step === 0 ? 0 : step === 1 ? Math.floor(within * removable) : removable;
  // While files go, count what is left; the last line goes when money.ts is merged.
  const lines =
    step < 2
      ? processFiles.slice(removed).reduce((total, file) => total + file.lines, 0)
      : processResult.lines;
  return { removed, files: totalFiles - removed, lines };
}

/**
 * "How it works": an introduction, then a stage pinned while you scroll.
 * Each quarter of the scroll plays one step; after the last one the page
 * scrolls on.
 */
export function Process() {
  const track = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({ target: track, offset: ["start start", "end end"] });
  const [progress, setProgress] = useState(0);
  useMotionValueEvent(scrollYProgress, "change", setProgress);

  const count = processSteps.length;
  const active = Math.min(count - 1, Math.floor(progress * count));
  const within = (step: number) => clamp(progress * count - step);
  const left = remaining(active, within(active));
  const step = processSteps[active];

  return (
    <section aria-labelledby="process-title" className="pt-20 lg:pt-28">
      <Container>
        <Reveal>
          <SectionIntro id="process-title" eyebrow={processSection.eyebrow} title={processSection.title}>
            {processSection.intro}
          </SectionIntro>
        </Reveal>
        <ol className="sr-only">
          {processSteps.map((item) => (
            <li key={item.title}>
              {item.title}. {item.body}
            </li>
          ))}
        </ol>
      </Container>

      <div ref={track} className="relative h-[400vh]">
        {/* Pinned from the very top and opaque, so the margin drawings behind the
            page do not slide past while the stage holds still. */}
        <div className="sticky top-0 flex h-svh flex-col justify-center overflow-hidden bg-canvas pt-(--header-height)">
          <Container className="w-full">
            <div aria-hidden>
              <ol className="grid grid-cols-4 gap-3 sm:gap-6">
                {processSteps.map((item, index) => {
                  const state = index === active ? "now" : index < active ? "done" : "next";
                  return (
                    <li key={item.title} className="min-w-0">
                      <div className="h-0.5 overflow-hidden rounded-full bg-border">
                        <div
                          className="h-full bg-accent"
                          style={{ width: `${within(index) * 100}%` }}
                        />
                      </div>
                      <p
                        className={cn(
                          "mt-4 font-display text-[32px] font-medium leading-none tracking-[-0.03em] tabular-nums transition-colors duration-300 sm:text-[44px] lg:mt-5 lg:text-[56px] short:mt-3 short:text-[40px]",
                          state === "now"
                            ? "text-ink"
                            : state === "done"
                              ? "text-ink-soft"
                              : "text-subtle",
                        )}
                      >
                        {String(index + 1).padStart(2, "0")}
                      </p>
                      <p
                        className={cn(
                          "mt-3 hidden truncate text-label transition-colors duration-300 md:block short:mt-2",
                          state === "next" ? "text-subtle" : "text-ink",
                        )}
                      >
                        {item.title}
                      </p>
                      <p
                        className={cn(
                          "mt-1 hidden truncate text-body-sm transition-colors duration-300 lg:block",
                          state === "next" ? "text-subtle" : "text-muted",
                        )}
                      >
                        {item.line}
                      </p>
                    </li>
                  );
                })}
              </ol>

              <div className="mt-8 grid gap-6 lg:mt-10 short:mt-6 lg:grid-cols-[minmax(0,4fr)_minmax(0,8fr)] lg:items-center lg:gap-14">
                <div>
                  <div className="min-h-[156px] sm:min-h-[176px] lg:min-h-[220px]">
                    <AnimatePresence mode="wait" initial={false}>
                      <motion.div
                        key={active}
                        initial={{ opacity: 0, y: 14 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: -14 }}
                        transition={{ duration: 0.3, ease }}
                      >
                        <p className="font-mono text-code text-accent-ink">
                          {fill(processSection.step, { step: active + 1, total: count })}
                        </p>
                        <h3 className="mt-3 text-[24px] leading-[1.15] sm:text-[30px] lg:text-[34px]">
                          {step.title}
                        </h3>
                        <p className="mt-3 text-body-sm text-muted sm:text-body lg:mt-4 lg:text-body-lg">
                          {step.body}
                        </p>
                      </motion.div>
                    </AnimatePresence>
                  </div>
                  <div className="hidden grid-cols-2 gap-8 border-t border-border pt-6 lg:grid">
                    <Meter label={processSection.meters.files} value={left.files} total={totalFiles} />
                    <Meter label={processSection.meters.lines} value={left.lines} total={totalLines} />
                  </div>
                </div>
                <Stage
                  step={active}
                  within={within(active)}
                  removed={left.removed}
                  lines={left.lines}
                />
              </div>
            </div>
          </Container>

          <motion.p
            aria-hidden
            animate={{ opacity: progress < 0.97 ? 1 : 0 }}
            className="absolute inset-x-0 bottom-5 hidden items-center justify-center gap-1.5 text-label-sm text-subtle sm:flex"
          >
            {processSection.keepScrolling}
            <motion.span
              animate={{ y: [0, 3, 0] }}
              transition={{ duration: 1.4, repeat: Infinity }}
            >
              <AltArrowDownIcon size={14} />
            </motion.span>
          </motion.p>
        </div>
      </div>
    </section>
  );
}

/** A count that falls as the project shrinks, with a bar against the original size. */
function Meter({ label, value, total }: { label: string; value: number; total: number }) {
  return (
    <div>
      <p className="text-body-sm text-muted">{label}</p>
      <p className="mt-1.5 font-display text-[36px] font-semibold leading-none tracking-[-0.02em] text-ink tabular-nums">
        {value}
        <span className="ml-1.5 text-body font-medium tracking-normal text-subtle">
          {fill(processSection.meters.total, { total })}
        </span>
      </p>
      <div className="mt-3 h-1 overflow-hidden rounded-full bg-surface-strong">
        <motion.div
          className="h-full rounded-full bg-accent"
          animate={{ width: `${(value / total) * 100}%` }}
          transition={{ duration: 0.25, ease }}
        />
      </div>
    </div>
  );
}

/** The panel that shows the project shrinking, step by step. */
function Stage({
  step,
  within,
  removed,
  lines,
}: {
  step: number;
  within: number;
  removed: number;
  lines: number;
}) {
  const files = processFiles.slice(removed);
  const view = step < 2 ? "files" : step === 2 ? "checks" : "result";

  return (
    <div className="flex h-[340px] flex-col overflow-hidden rounded-xl border border-border bg-panel sm:h-[400px] lg:h-[460px] short:h-[400px]">
      <div className="flex flex-none items-center gap-3 border-b border-border bg-panel px-5 py-3">
        <FolderCodeIcon size={18} className="text-accent-ink" />
        <span className="font-mono text-code text-ink">
          {step === 3 ? processResult.folder : processSection.project}
        </span>
        <span className="ml-auto flex gap-4 font-mono text-code text-muted lg:hidden">
          <Counter value={files.length} unit={files.length === 1 ? units.file[0] : units.file[1]} />
          <Counter value={lines} unit={units.line[1]} />
        </span>
        <span className="ml-auto hidden font-mono text-code text-muted lg:inline">
          {processSection.states[view]}
        </span>
      </div>
      <div className="relative min-h-0 flex-1 p-4 sm:p-5">
        <AnimatePresence mode="wait">
          <motion.div
            key={view}
            initial={{ opacity: 0, y: 12 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -12 }}
            transition={{ duration: 0.3, ease }}
            className="h-full"
          >
            {view === "files" && <FileView files={files} step={step} within={within} />}
            {view === "checks" && <CheckView within={within} />}
            {view === "result" && <ResultView within={within} />}
          </motion.div>
        </AnimatePresence>
      </div>
    </div>
  );
}

function Counter({ value, unit }: { value: number; unit: string }) {
  return (
    <span>
      <span className="text-ink">{value}</span> {unit}
    </span>
  );
}

function FileView({
  files,
  step,
  within,
}: {
  files: readonly ProcessFile[];
  step: number;
  within: number;
}) {
  const runs = step === 0 ? (within > 0.6 ? 2 : within > 0.2 ? 1 : 0) : 2;
  return (
    <div className="flex h-full flex-col gap-3">
      <div className="flex flex-wrap gap-2">
        {[1, 2].map((run) => (
          <Pill key={run} on={run <= runs}>
            {fill(processSection.run, { run })}
          </Pill>
        ))}
        <Pill on={runs === 2} tone="accent">
          {processSection.agree}
        </Pill>
      </div>
      <ul className="min-h-0 flex-1 space-y-1 overflow-hidden [mask-image:linear-gradient(to_bottom,black_80%,transparent)]">
        <AnimatePresence initial={false}>
          {[...files]
            .sort((a, b) => Number(Boolean(b.failing)) - Number(Boolean(a.failing)))
            .map((file) => (
              <motion.li
                key={file.path}
                layout
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0, x: 24, transition: { duration: 0.2 } }}
                transition={{ duration: 0.3, ease }}
                className={cn(
                  "flex items-center gap-2.5 rounded-md border px-3 py-1.5 font-mono text-code",
                  file.failing
                    ? "border-danger/30 bg-panel text-ink"
                    : "border-transparent bg-surface text-ink-soft",
                )}
              >
                <CodeFileIcon size={14} className="flex-none text-subtle" />
                <span className="truncate">{file.path}</span>
                {file.failing && (
                  <span className="rounded-full bg-danger/10 px-2 text-danger">{processSection.error}</span>
                )}
                <span className="ml-auto flex-none text-subtle">{file.lines}</span>
              </motion.li>
            ))}
        </AnimatePresence>
      </ul>
    </div>
  );
}

function CheckView({ within }: { within: number }) {
  const shown = Math.max(1, Math.ceil(within * processChecks.length));
  return (
    <div className="flex h-full flex-col gap-3">
      <p className="truncate font-mono text-code text-muted">
        {processSection.target} <span className="text-danger">{processError}</span>
      </p>
      <ul className="space-y-2">
        <AnimatePresence initial={false}>
          {processChecks.slice(0, shown).map((check) => (
            <motion.li
              key={check.change}
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.3, ease }}
              className="flex items-center gap-3 rounded-lg border border-border bg-panel px-3 py-2.5"
            >
              <span
                className={cn(
                  "flex size-6 flex-none items-center justify-center rounded-full",
                  check.kept ? "bg-accent-soft text-accent-ink" : "bg-surface-strong text-muted",
                )}
              >
                {check.kept ? <CheckIcon size={14} /> : <CloseIcon size={14} />}
              </span>
              <span className="min-w-0 flex-1 truncate text-body-sm text-ink">{check.change}</span>
              <span className="hidden flex-none font-mono text-code text-muted sm:inline">
                {check.result}
              </span>
              <span
                className={cn(
                  "flex-none rounded-full px-2 text-label-sm",
                  check.kept ? "bg-accent-soft text-accent-ink" : "bg-surface-strong text-muted",
                )}
              >
                {check.kept ? processSection.kept : processSection.undone}
              </span>
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </div>
  );
}

function ResultView({ within }: { within: number }) {
  const rows: { icon: ReactNode; title: string; detail: string; wide?: boolean }[] = [
    {
      icon: <CodeFileIcon size={16} />,
      title: processResult.file,
      detail: fill(processSection.result.file, { lines: processResult.lines }),
    },
    {
      icon: <BoxIcon size={16} />,
      title: processSection.result.packages,
      detail: fill(processSection.result.removed, { packages: processResult.removed.join(", ") }),
    },
    {
      icon: <DocumentTextIcon size={16} />,
      title: processSection.result.readme,
      detail: processSection.result.readmeDetail,
      wide: true,
    },
  ];
  const shown = Math.max(1, Math.ceil(within * (rows.length + 1)));
  return (
    <div className="flex h-full flex-col gap-2.5">
      {rows.slice(0, shown).map((row) => (
        <motion.div
          key={row.title}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.3, ease }}
          className={cn(
            "gap-3 rounded-lg border border-border bg-panel p-3",
            row.wide ? "hidden sm:flex" : "flex",
          )}
        >
          <span className="flex size-8 flex-none items-center justify-center rounded-md bg-accent-soft text-accent-ink">
            {row.icon}
          </span>
          <span className="min-w-0">
            <span className="block truncate font-mono text-code text-ink">{row.title}</span>
            <span className="mt-0.5 block text-body-sm text-muted">{row.detail}</span>
          </span>
        </motion.div>
      ))}
      {shown > rows.length && (
        <motion.div
          initial={{ opacity: 0, scale: 0.96 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ duration: 0.35, ease }}
          className="mt-auto flex items-center gap-2.5 px-1"
        >
          <ShieldCheckIcon size={20} className="flex-none text-accent-ink" />
          <span className="text-label text-ink">{processSection.result.verified}</span>
        </motion.div>
      )}
    </div>
  );
}

function Pill({
  on,
  tone = "neutral",
  children,
}: {
  on: boolean;
  tone?: "neutral" | "accent";
  children: ReactNode;
}) {
  return (
    <motion.span
      animate={{ opacity: on ? 1 : 0.35 }}
      className={cn(
        "inline-flex h-7 items-center gap-1.5 rounded-full border px-3 text-label-sm",
        tone === "accent" && on
          ? "border-accent-line bg-accent-soft text-accent-ink"
          : "border-border bg-panel text-ink-soft",
      )}
    >
      {on && <CheckIcon size={12} />}
      {children}
    </motion.span>
  );
}
