"use client";

import { ArrowRightIcon, ChartIcon, ListIcon } from "@solar-icons/react/linear";
import { motion } from "framer-motion";
import { useState } from "react";

import { FilesArt, LinesArt, PackagesArt, TimeArt } from "@/components/illustrations/results";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { site } from "@/config/site";
import { exampleResults } from "@/data/examples";
import { resultStats, resultsSection } from "@/data/results";
import { units, words } from "@/data/ui";
import { cn } from "@/lib/cn";
import { count, fill, formatTime, reduction } from "@/lib/format";
import { ease } from "@/lib/motion";
import type { ExampleResult } from "@/types/examples";

const illustrations = { lines: LinesArt, files: FilesArt, packages: PackagesArt, time: TimeArt };
const views = { chart: ChartIcon, table: ListIcon };
const series = ["before", "after"] as const;
const barStyles = {
  before: "bg-border bg-[repeating-linear-gradient(115deg,transparent_0_3px,color-mix(in_srgb,var(--color-muted)_36%,transparent)_3px_5px)] dark:bg-border-strong",
  after: "bg-accent",
};
const maxLines = Math.max(...exampleResults.map((result) => result.before.lines));

export function Results() {
  const [view, setView] = useState<keyof typeof views>("chart");

  return (
    <section id="results" aria-labelledby="results-title" className="py-section">
      <Container>
        <SectionIntro
          id="results-title"
          eyebrow={resultsSection.eyebrow}
          title={resultsSection.title}
          underlineLast={2}
          className="[&>p]:text-balance"
        >
          {resultsSection.intro}
        </SectionIntro>

        <div className="mt-12 sm:mt-14">
          <dl className="grid grid-cols-2 gap-x-4 gap-y-8 lg:grid-cols-4 lg:gap-0 lg:divide-x lg:divide-border-strong">
            {resultStats.map((stat) => {
              const Art = illustrations[stat.id];
              return (
                <div key={stat.id} className="flex flex-col items-center text-center">
                  <dt className="mt-3 text-label sm:text-label-lg">{stat.label}</dt>
                  <dd className="order-first flex flex-col items-center gap-2 font-display text-[clamp(24px,7vw,32px)] font-semibold leading-none tracking-tight sm:flex-row sm:gap-3 xl:text-[36px]">
                    <Art />
                    {stat.value}
                  </dd>
                  <dd className="mt-1 text-body-sm text-muted">{stat.detail}</dd>
                </div>
              );
            })}
          </dl>
        </div>

        <div className="card-scale mt-10 rounded-xl border border-border bg-panel sm:mt-12">
          <div className="flex flex-wrap items-center gap-3 px-4 py-4 sm:gap-6 sm:px-6">
            <h3 className="text-label-lg sm:text-[18px]">
              {view === "chart" ? resultsSection.panelTitle : resultsSection.tableTitle}
            </h3>
            <div className="order-last flex w-full items-center gap-4 text-body-sm text-muted sm:order-none sm:w-auto">
              {view === "table" ? (
                <span className="flex items-center gap-2">
                  {words.before} <ArrowRightIcon size={16} aria-hidden /> {words.after}
                </span>
              ) : series.map((key) => (
                <span key={key} className="flex items-center gap-2">
                  <span className={cn("h-2.5 w-5 rounded-sm", barStyles[key])} aria-hidden />
                  {words[key]}
                </span>
              ))}
            </div>
            <div
              className="ml-auto flex rounded-full border border-border bg-surface p-0.5"
              role="group"
              aria-label={resultsSection.viewsLabel}
            >
              {(["chart", "table"] as const).map((option) => {
                const Icon = views[option];
                return (
                  <button
                    key={option}
                    type="button"
                    aria-pressed={view === option}
                    onClick={() => setView(option)}
                    className="flex h-8 items-center gap-1.5 rounded-full px-3 text-label text-muted transition-colors hover:text-ink aria-pressed:bg-ink aria-pressed:text-panel"
                  >
                    <Icon className="hidden sm:block" size={16} aria-hidden />
                    {resultsSection.views[option]}
                  </button>
                );
              })}
            </div>
          </div>

          {/* Both views contribute to the same track so switching never moves the footer. */}
          <div className="grid border-y border-border">
            {(["chart", "table"] as const).map((option) => (
              <motion.div
                key={option}
                className="col-start-1 row-start-1 min-w-0"
                initial={false}
                animate={{ opacity: view === option ? 1 : 0 }}
                transition={{ duration: 0.22, ease }}
                inert={view !== option}
                aria-hidden={view !== option}
              >
                {option === "chart" ? <Chart /> : <Table />}
              </motion.div>
            ))}
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-4 text-body-sm text-muted sm:px-6">
            <span>{resultsSection.footnote}</span>
            <a href="/guides/pytest-failure" className="text-label text-ink hover:text-accent-ink">
              Try a pytest reduction
            </a>
            <a
              href={`${site.repository}/tree/main/examples`}
              target="_blank"
              rel="noreferrer"
              className="group inline-flex items-center gap-1.5 text-label text-ink hover:text-accent-ink"
            >
              {resultsSection.examplesLink}
              <ArrowRightIcon size={16} aria-hidden className="transition-transform motion-safe:group-hover:translate-x-1" />
            </a>
          </div>
        </div>
      </Container>
    </section>
  );
}

function Project({ result }: { result: ExampleResult }) {
  return (
    <div>
      <p className="font-mono text-label text-ink">{result.name}</p>
      <p className="mt-0.5 text-body-sm text-muted">{result.kind}</p>
    </div>
  );
}

function Savings({ result }: { result: ExampleResult }) {
  return (
    <span className="font-display text-[20px] font-semibold leading-none tracking-tight tabular-nums sm:text-[22px]">
      {fill(resultsSection.reduced, { percent: reduction(result.before.lines, result.after.lines) })}
    </span>
  );
}

function Chart() {
  return (
    <ul className="grid h-full auto-rows-fr divide-y divide-border">
      {exampleResults.map((result, index) => (
        <li
          key={result.name}
          tabIndex={0}
          className="group grid grid-cols-[1fr_auto] items-center gap-x-3 gap-y-4 px-4 py-4 transition-colors hover:bg-surface focus:bg-surface focus-visible:-outline-offset-2 md:grid-cols-[minmax(145px,22%)_1fr_auto] md:gap-6 sm:px-6"
        >
          <Project result={result} />
          <div className="relative col-span-full row-start-2 grid gap-2.5 pr-10 md:col-span-1 md:col-start-2 md:row-start-1">
            {series.map((key) => (
              <div key={key} className="relative h-3">
                <motion.div
                  className={cn("h-full origin-left rounded-sm", barStyles[key])}
                  style={{ width: `${(result[key].lines / maxLines) * 100}%` }}
                  initial={{ scaleX: 0 }}
                  whileInView={{ scaleX: 1 }}
                  viewport={{ once: true }}
                  transition={{ ease, duration: 0.65, delay: index * 0.05 }}
                />
                <span
                  className="absolute top-1/2 ml-2 -translate-y-1/2 font-mono text-[13px] tabular-nums"
                  style={{ left: `${(result[key].lines / maxLines) * 100}%` }}
                >
                  <span className="sr-only">{words[key]} </span>
                  {result[key].lines}
                </span>
              </div>
            ))}
            <div className="pointer-events-none absolute bottom-full z-10 mb-3 w-max max-w-full translate-y-1 rounded-lg bg-terminal px-3 py-2 text-body-sm text-terminal-text opacity-0 transition duration-200 group-hover:translate-y-0 group-hover:opacity-100 group-focus-visible:translate-y-0 group-focus-visible:opacity-100">
              <p className="font-mono text-code text-accent">{fill(resultsSection.folder, { name: result.name })}</p>
              <p className="mt-1">
                {result.before.files} → {count(result.after.files, units.file)} · {formatTime(result.seconds)}
              </p>
              {result.removed.length > 0 && (
                <p>{fill(resultsSection.removed, { dependencies: count(result.removed.length, units.dependency) })}</p>
              )}
            </div>
          </div>
          <div className="text-right sm:w-20">
            <Savings result={result} />
            <p className="mt-1 text-body-sm text-muted">{fill(words.seconds, { seconds: result.seconds })}</p>
          </div>
        </li>
      ))}
    </ul>
  );
}

const labels = resultsSection.table;

function Table() {
  return (
    <table className="h-full w-full text-left text-body-sm max-md:block">
      <caption className="sr-only">{resultsSection.tableTitle}</caption>
      <thead className="bg-surface font-mono text-code uppercase text-muted max-md:sr-only">
        <tr>
          {Object.values(labels).map((label) => (
            <th key={label} scope="col" className="whitespace-nowrap px-3 py-3 font-normal first:pl-6 last:pr-6">
              {label}
            </th>
          ))}
        </tr>
      </thead>
      <tbody className="divide-y divide-border max-md:grid max-md:h-full">
        {exampleResults.map((result) => (
          <tr
            key={result.name}
            className="tabular-nums transition-colors hover:bg-surface max-md:grid max-md:grid-cols-[1fr_1fr_auto] max-md:items-center max-md:gap-2 max-md:px-4 max-md:py-3 md:[&>*]:px-3 md:[&>*]:py-3"
          >
            <th scope="row" className="col-span-2 font-normal md:first:pl-6"><Project result={result} /></th>
            {(["lines", "files"] as const).map((field) => (
              <td key={field} className="whitespace-nowrap">
                <span className="block text-code text-muted md:hidden">{labels[field]}</span>
                <span className="text-muted">{result.before[field]} → </span>
                <span className="font-semibold">{result.after[field]}</span>
              </td>
            ))}
            <td className="col-start-3 row-start-1 max-md:text-right"><Savings result={result} /></td>
            <td className="whitespace-nowrap max-md:text-right">
              <span className="block text-code text-muted md:hidden">{labels.time}</span>
              {fill(words.seconds, { seconds: result.seconds })}
            </td>
            <td className="col-span-full font-mono text-code text-muted md:w-[28%] md:last:pr-6">
              <span className="font-sans md:hidden">{labels.removed} · </span>
              {result.removed.length ? result.removed.join(", ") : words.none}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
