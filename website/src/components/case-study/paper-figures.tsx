import type { ReactNode } from "react";

import { processArt } from "@/components/illustrations/process";
import { PackagesArt } from "@/components/illustrations/results";
import { bisectTimes, paperSteps } from "@/data/paper";
import { cn } from "@/lib/cn";

/** A link to one entry in the reference list. */
export function Cite({ n }: { n: number }) {
  return (
    <a href={`#ref-${n}`} aria-label={`Reference ${n}`} className="whitespace-nowrap text-accent-ink! no-underline! hover:underline!">
      [{n}]
    </a>
  );
}

export function Figure({ n, caption, children }: { n: number; caption: string; children: ReactNode }) {
  return (
    <figure className="not-prose my-10">
      {children}
      <figcaption className="mt-4 text-pretty text-body-sm text-muted">
        <span className="font-mono text-code uppercase text-accent-ink">Figure {n}.</span> {caption}
      </figcaption>
    </figure>
  );
}

/** A caption above a Markdown table. */
export function TableCaption({ n, children }: { n: number; children: ReactNode }) {
  return (
    <p className="not-prose mt-9 mb-3 text-pretty text-body-sm text-muted">
      <span className="font-mono text-code uppercase text-accent-ink">Table {n}.</span> {children}
    </p>
  );
}

const [Capture, Reduce, Check, Export] = processArt;
const stepArt = [Capture, Reduce, Check, PackagesArt, Export];

export function StepsDiagram() {
  return (
    <div className="rounded-xl border border-border bg-panel p-5 sm:p-6">
      <ol className="grid gap-5 sm:grid-cols-5">
        {paperSteps.map((step, index) => {
          const Art = stepArt[index];
          return (
            <li key={step.title} className="relative grid grid-cols-[56px_1fr] gap-3 sm:block">
              <div className="flex h-12 w-14 justify-center text-ink-soft sm:mb-4 [&>svg]:h-full">
                <Art />
              </div>
              <div className={cn(
                "border-l-2 pl-3 sm:border-t-2 sm:border-l-0 sm:pt-3 sm:pl-0",
                step.repeats ? "border-accent" : "border-border",
              )}>
                <p className="text-label font-semibold text-ink">{step.title}</p>
                <p className="mt-1 text-body-sm text-muted">{step.body}</p>
              </div>
              {index < paperSteps.length - 1 && (
                <span aria-hidden className="absolute top-3 -right-1 hidden text-muted sm:block">→</span>
              )}
            </li>
          );
        })}
      </ol>
      <p className="mt-4 text-body-sm text-accent-ink sm:ml-[20%] sm:w-2/5">
        <span aria-hidden className="mb-2 hidden h-2 rounded-b-md border-x border-b border-accent sm:block" />
        Propose and Check repeat until nothing changes or time runs out.
      </p>
    </div>
  );
}

const ticks = [
  { seconds: 10, label: "10 s" },
  { seconds: 60, label: "1 min" },
  { seconds: 600, label: "10 min" },
];
const [first, last] = [6, 700];
const position = (seconds: number) => (Math.log(seconds / first) / Math.log(last / first)) * 100;

// Give coincident runs separate rows, without moving them along the time axis.
// 3.5% leaves at least 8px between centres even on the narrow phone chart.
function TimePlot({ seconds }: { seconds: number[] }) {
  const ends: number[] = [];
  const points = seconds.map((time) => {
    const x = position(time);
    let row = ends.findIndex((lastX) => x - lastX >= 3.5);
    if (row === -1) row = ends.length;
    ends[row] = x;
    return { time, x, row };
  });

  return (
    <div className="relative min-h-9" style={{ height: ends.length * 9 }}>
      {ticks.map((tick) => (
        <span key={tick.seconds} aria-hidden className="absolute -inset-y-3 border-l border-border" style={{ left: position(tick.seconds) + "%" }} />
      ))}
      {points.map(({ time, x, row }, index) => (
        <span
          key={index}
          title={`${time} seconds`}
          className="absolute size-2 -translate-1/2 rounded-full border border-accent-ink bg-accent hover:z-10 hover:scale-150 dark:border-surface"
          style={{ left: `${x}%`, top: `${((row + 0.5) / ends.length) * 100}%` }}
        />
      ))}
    </div>
  );
}

/** Figure 2: one dot for each run, on a logarithmic time axis. */
export function BisectTimes() {
  return (
    <div className="rounded-xl border border-border bg-panel p-4 sm:p-6">
      <ul className="space-y-6">
        {bisectTimes.map(({ kind, median, seconds }) => (
          <li key={kind} className="grid gap-x-5 gap-y-1 sm:grid-cols-[9.5rem_1fr] sm:items-center">
            <p className="flex flex-wrap items-baseline justify-between gap-x-3 text-body-sm sm:block">
              <span className="text-ink">{kind}</span>
              <span className="text-[13px] text-muted sm:block">
                median {median}, {seconds.length} runs
              </span>
            </p>
            <TimePlot seconds={seconds} />
          </li>
        ))}
      </ul>
      <div aria-hidden className="relative mt-3 h-5 text-[13px] text-muted sm:ml-[10.75rem]">
        {ticks.map((tick) => (
          <span key={tick.seconds} className="absolute -translate-x-1/2 whitespace-nowrap" style={{ left: position(tick.seconds) + "%" }}>
            {tick.label}
          </span>
        ))}
      </div>
    </div>
  );
}
