"use client";

import { ArrowRightIcon } from "@solar-icons/react/linear";
import { AnimatePresence, motion } from "framer-motion";
import { useState } from "react";

import { exampleResults } from "@/data/examples";
import { resultStats, resultsSection } from "@/data/results";
import { units, words } from "@/data/ui";
import type { ExampleResult } from "@/types/examples";
import { site } from "@/config/site";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";
import { cn } from "@/lib/cn";
import { count, fill, formatTime, reduction } from "@/lib/format";
import { ease } from "@/lib/motion";

/** The line scale of the chart, chosen so the largest example's label fits. */
const scaleMax = 300;
const ticks = [0, 100, 200, 300];
const at = (lines: number) => `${(lines / scaleMax) * 100}%`;

export function Results() {
  const [view, setView] = useState<"chart" | "table">("chart");

  return (
    <section className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro eyebrow={resultsSection.eyebrow} title={resultsSection.title}>
            {resultsSection.intro}
          </SectionIntro>
        </Reveal>

        <Reveal delay={0.08} className="mt-14 grid gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-4">
          {resultStats.map((stat) => (
            <div key={stat.label} className="border-t border-border pt-5">
              <p className="text-body-sm text-muted">{stat.label}</p>
              <p className="mt-2 font-display text-[40px] font-semibold leading-none tracking-[-0.02em] text-ink">
                {stat.value}
              </p>
              <p className="mt-3 max-w-[16rem] text-body-sm text-muted">{stat.detail}</p>
            </div>
          ))}
        </Reveal>

        <Reveal delay={0.14} className="mt-14 rounded-xl border border-border bg-white">
          <div className="flex flex-wrap items-center justify-between gap-4 px-5 py-4">
            <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
              <p className="text-label text-ink">{resultsSection.panelTitle}</p>
              <div
                className={cn(
                  "flex items-center gap-4 text-body-sm text-muted transition-opacity duration-300",
                  view !== "chart" && "opacity-0",
                )}
                aria-hidden
              >
                <span className="flex items-center gap-2">
                  <span className="size-3 rounded-full border-2 border-subtle bg-white" />
                  {words.before}
                </span>
                <span className="flex items-center gap-2">
                  <span className="size-3 rounded-full bg-accent" />
                  {words.after}
                </span>
              </div>
            </div>
            <div
              className="flex rounded-full border border-border p-0.5"
              role="group"
              aria-label={resultsSection.viewsLabel}
            >
              {(["chart", "table"] as const).map((option) => (
                <button
                  key={option}
                  type="button"
                  aria-pressed={view === option}
                  onClick={() => setView(option)}
                  className={cn(
                    "h-7 rounded-full px-3 text-label transition-colors",
                    view === option ? "bg-surface-strong text-ink" : "text-muted hover:text-ink",
                  )}
                >
                  {resultsSection.views[option]}
                </button>
              ))}
            </div>
          </div>

          {/* Both views share one grid cell, so the panel keeps the taller one's height. */}
          <div className="grid">
            {(["chart", "table"] as const).map((option) => {
              const shown = view === option;
              return (
                <motion.div
                  key={option}
                  className="col-start-1 row-start-1 min-w-0"
                  initial={false}
                  animate={{ opacity: shown ? 1 : 0, y: shown ? 0 : 6 }}
                  transition={{ duration: 0.3, ease }}
                  inert={!shown}
                  aria-hidden={!shown}
                >
                  {option === "chart" ? <Chart /> : <Table />}
                </motion.div>
              );
            })}
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-border px-5 py-3.5 text-body-sm text-muted">
            <span>{resultsSection.footnote}</span>
            <a
              href={`${site.repository}/tree/main/examples`}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1.5 text-label text-ink hover:text-accent-ink"
            >
              {resultsSection.examplesLink}
              <ArrowRightIcon size={14} aria-hidden />
            </a>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}

const row = "grid gap-3 px-5 md:grid-cols-[200px_minmax(0,1fr)_96px] md:items-center md:gap-6";

/** A dumbbell per example: from the lines it had to the lines that are left. */
function Chart() {
  const [active, setActive] = useState<number | null>(null);

  return (
    <div>
      {exampleResults.map((result, index) => {
        const motionProps = {
          viewport: { once: true, margin: "-40px" },
          transition: { duration: 0.9, delay: 0.15 + index * 0.08, ease },
        };
        return (
          <div
            key={result.name}
            tabIndex={0}
            aria-label={fill(resultsSection.rowLabel, {
              name: result.name,
              before: result.before.lines,
              after: result.after.lines,
              time: formatTime(result.seconds),
            })}
            onMouseEnter={() => setActive(index)}
            onMouseLeave={() => setActive(null)}
            onFocus={() => setActive(index)}
            onBlur={() => setActive(null)}
            className={cn(
              row,
              "border-t border-border py-4 transition-colors",
              active === index && "bg-surface-strong/60",
            )}
          >
            <div className="min-w-0">
              <p className="font-mono text-label text-ink">{result.name}</p>
              <p className="truncate text-body-sm text-muted">{result.kind}</p>
            </div>

            <div className="relative h-10" aria-hidden>
              {ticks.map((tick) => (
                <span
                  key={tick}
                  className="absolute inset-y-0 w-px bg-border/70"
                  style={{ left: at(tick) }}
                />
              ))}
              <motion.span
                className="absolute top-1/2 h-[2px] -translate-y-1/2 bg-accent-line"
                initial={{ left: at(result.before.lines), width: "0%" }}
                whileInView={{
                  left: at(result.after.lines),
                  width: at(result.before.lines - result.after.lines),
                }}
                {...motionProps}
              />
              <span
                className="absolute top-1/2 size-3 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-subtle bg-white"
                style={{ left: at(result.before.lines) }}
              />
              <span
                className="absolute top-1/2 ml-3 -translate-y-1/2 font-mono text-code text-muted"
                style={{ left: at(result.before.lines) }}
              >
                {result.before.lines}
              </span>
              <motion.span
                className="absolute top-1/2 size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-accent ring-2 ring-white"
                initial={{ left: at(result.before.lines) }}
                whileInView={{ left: at(result.after.lines) }}
                {...motionProps}
              />
              <AnimatePresence>{active === index && <Tooltip result={result} />}</AnimatePresence>
            </div>

            <div className="flex items-baseline gap-3 md:block md:text-right" aria-hidden>
              <p className="font-display text-[22px] font-semibold leading-none text-ink">
                {fill(resultsSection.reduced, {
                  percent: reduction(result.before.lines, result.after.lines),
                })}
              </p>
              <p className="text-body-sm text-muted md:mt-1.5">
                {fill(resultsSection.left, { lines: result.after.lines })}
              </p>
            </div>
          </div>
        );
      })}

      <div className={cn(row, "border-t border-border py-3")} aria-hidden>
        <span className="hidden md:block" />
        <div className="relative h-4 font-mono text-code text-subtle">
          {ticks.map((tick) => (
            <span
              key={tick}
              className={cn(
                "absolute",
                tick === 0 ? "" : tick === scaleMax ? "-translate-x-full" : "-translate-x-1/2",
              )}
              style={{ left: at(tick) }}
            >
              {tick}
            </span>
          ))}
        </div>
        <span className="hidden text-right font-mono text-code text-subtle md:block">{resultsSection.axis}</span>
      </div>
    </div>
  );
}

function Tooltip({ result }: { result: ExampleResult }) {
  const removed = result.removed.length;
  return (
    <motion.div
      initial={{ opacity: 0, y: 4 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: 4 }}
      transition={{ duration: 0.15 }}
      className="pointer-events-none absolute bottom-full z-10 mb-1 w-max max-w-[18rem] rounded-md bg-ink px-3 py-2.5 text-body-sm text-white"
      style={{ left: `max(0px, min(${at(result.after.lines)}, calc(100% - 18rem)))` }}
    >
      <p className="font-mono text-code text-terminal-muted">
        {fill(resultsSection.folder, { name: result.name })}
      </p>
      <p className="mt-1">
        {result.before.lines} → {count(result.after.lines, units.line)} · {result.before.files} →{" "}
        {count(result.after.files, units.file)}
      </p>
      <p className="text-terminal-muted">
        {formatTime(result.seconds)}
        {removed > 0 &&
          ` · ${fill(resultsSection.removed, { dependencies: count(removed, units.dependency) })}`}
      </p>
    </motion.div>
  );
}

const heading = "whitespace-nowrap px-5 py-3 font-mono text-code font-normal uppercase text-muted";

function Table() {
  return (
    <div className="overflow-x-auto border-t border-border">
      <table className="w-full min-w-[760px] text-left text-body-sm">
        <thead className="bg-surface">
          <tr>
            <th className={heading}>{resultsSection.table.example}</th>
            <th className={heading}>{resultsSection.table.before}</th>
            <th className={heading}>{resultsSection.table.after}</th>
            <th className={heading}>{resultsSection.table.reduced}</th>
            <th className={heading}>{resultsSection.table.time}</th>
            <th className={heading}>{resultsSection.table.removed}</th>
          </tr>
        </thead>
        <tbody>
          {exampleResults.map((result) => (
            <tr key={result.name} className="border-t border-border align-top">
              <td className="px-5 py-4">
                <p className="font-mono text-label text-ink">{result.name}</p>
                <p className="text-muted">{result.kind}</p>
              </td>
              <td className="whitespace-nowrap px-5 py-4 text-muted">
                {count(result.before.files, units.file)} · {count(result.before.lines, units.line)}
              </td>
              <td className="whitespace-nowrap px-5 py-4 text-ink">
                {count(result.after.files, units.file)} · {count(result.after.lines, units.line)}
              </td>
              <td className="px-5 py-4 text-ink">
                {reduction(result.before.lines, result.after.lines)}%
              </td>
              <td className="whitespace-nowrap px-5 py-4 text-muted">
                {fill(words.seconds, { seconds: result.seconds })}
              </td>
              <td className="px-5 py-4 font-mono text-code text-muted">
                {result.removed.length ? result.removed.join(", ") : words.none}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
