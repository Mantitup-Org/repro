import type { ReactNode } from "react";

import { bisectTimes, paperSteps } from "@/data/paper";
import { cn } from "@/lib/cn";

/** A link to one entry in the reference list. */
export function Cite({ n }: { n: number }) {
  return (
    <a href={`#ref-${n}`} aria-label={`Reference ${n}`} className="whitespace-nowrap no-underline! hover:underline!">
      [{n}]
    </a>
  );
}

export function Figure({ n, caption, children }: { n: number; caption: string; children: ReactNode }) {
  return (
    <figure className="not-prose my-10">
      {children}
      <figcaption className="mt-4 text-pretty text-body-sm text-muted">
        <span className="font-semibold text-ink">Figure {n}.</span> {caption}
      </figcaption>
    </figure>
  );
}

/** A caption above a Markdown table. */
export function TableCaption({ n, children }: { n: number; children: ReactNode }) {
  return (
    <p className="not-prose mt-9 mb-3 text-pretty text-body-sm text-muted">
      <span className="font-semibold text-ink">Table {n}.</span> {children}
    </p>
  );
}

/** Figure 1: the steps, with a bracket around the two that repeat. */
export function StepsDiagram() {
  return (
    <div className="rounded-lg border border-border bg-surface p-4 sm:p-5">
      <ol className="grid gap-x-7 gap-y-7 sm:grid-cols-5 sm:gap-x-5">
        {paperSteps.map((step, index) => (
          <li
            key={step.title}
            className={cn(
              "relative border-t-2 pt-3",
              step.repeats ? "border-accent" : "border-border-strong",
              // The arrow to the next step points down on a phone and right elsewhere.
              index < paperSteps.length - 1 &&
                "after:absolute after:text-muted after:content-['↓'] max-sm:after:-bottom-6 max-sm:after:left-0 sm:after:-top-[13px] sm:after:-right-[17px] sm:after:content-['→']",
            )}
          >
            <p className="text-label text-ink">{step.title}</p>
            <p className="mt-1 text-[13px] leading-snug text-muted">{step.body}</p>
          </li>
        ))}
        <li className="text-[13px] text-accent-ink max-sm:order-none sm:col-span-2 sm:col-start-2">
          <span aria-hidden className="mb-1.5 block h-2 rounded-b-md border-x border-b border-accent max-sm:hidden" />
          Propose and Check repeat until nothing changes or time runs out.
        </li>
      </ol>
    </div>
  );
}

const ticks = [
  { seconds: 10, label: "10 s" },
  { seconds: 60, label: "1 min" },
  { seconds: 600, label: "10 min" },
];
const [first, last] = [6, 700];
const at = (seconds: number) => `${((Math.log(seconds / first) / Math.log(last / first)) * 100).toFixed(2)}%`;

/** Figure 2: one dot for each run, on a logarithmic time axis. */
export function BisectTimes() {
  return (
    <div className="rounded-lg border border-border bg-surface p-4 sm:p-5">
      <ul className="space-y-4">
        {bisectTimes.map(({ kind, median, seconds }) => (
          <li key={kind} className="grid gap-x-5 gap-y-1 sm:grid-cols-[9.5rem_1fr] sm:items-center">
            <p className="flex items-baseline justify-between gap-3 text-body-sm sm:block">
              <span className="text-ink">{kind}</span>
              <span className="text-[13px] text-muted sm:block">
                median {median}, {seconds.length} runs
              </span>
            </p>
            <div className="relative h-9">
              {ticks.map((tick) => (
                <span key={tick.seconds} aria-hidden className="absolute -inset-y-3 border-l border-border" style={{ left: at(tick.seconds) }} />
              ))}
              {seconds.map((value, index) => (
                <span
                  key={index}
                  title={`${value} seconds`}
                  className="absolute size-2.5 -translate-1/2 rounded-full border border-accent-ink bg-accent hover:z-10 hover:scale-150 dark:border-surface"
                  // Three rows, so that runs with nearly the same time stay visible.
                  style={{ left: at(value), top: seconds.length > 2 ? `${22 + (index % 3) * 28}%` : "50%" }}
                />
              ))}
            </div>
          </li>
        ))}
      </ul>
      <div aria-hidden className="relative mt-3 h-5 text-[13px] text-muted sm:ml-[10.75rem]">
        {ticks.map((tick) => (
          <span key={tick.seconds} className="absolute -translate-x-1/2 whitespace-nowrap" style={{ left: at(tick.seconds) }}>
            {tick.label}
          </span>
        ))}
      </div>
    </div>
  );
}
