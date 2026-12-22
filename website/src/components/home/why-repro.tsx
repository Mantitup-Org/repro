import { ArrowRightIcon, CheckCircleIcon, CloseCircleIcon, StarsIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { whyColumns, whyRows, whySection } from "@/data/why";
import type { WhyColumn } from "@/types/why";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";
import { cn } from "@/lib/cn";

const icons: Record<WhyColumn["key"], typeof CheckCircleIcon> = {
  rewritten: CloseCircleIcon,
  reduced: CheckCircleIcon,
};

/** The topic, then one cell per column. On phones the topic sits above the pair. */
const grid = "grid grid-cols-2 md:grid-cols-[11rem_minmax(0,1fr)_minmax(0,1fr)]";

/** Why a reduced example beats a rewritten one, point by point. */
export function WhyRepro() {
  return (
    <section className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro eyebrow={whySection.eyebrow} title={whySection.title}>
            {whySection.intro}
          </SectionIntro>
        </Reveal>

        <Reveal
          delay={0.1}
          className="mx-auto mt-14 max-w-5xl overflow-hidden rounded-xl border border-border bg-panel"
        >
          <div className={grid}>
            <div className="hidden md:block" />
            {whyColumns.map((column) => {
              const reduced = column.key === "reduced";
              return (
                <div
                  key={column.key}
                  className={cn(
                    "relative px-4 pb-4 pt-5 sm:px-6",
                    reduced ? "border-l border-border" : "bg-surface",
                  )}
                >
                  {reduced && <span aria-hidden className="absolute inset-x-0 top-0 h-[2px] bg-accent" />}
                  <p
                    className={cn(
                      "font-display text-[17px] font-semibold sm:text-[20px]",
                      reduced ? "text-ink" : "text-muted",
                    )}
                  >
                    {column.title}
                  </p>
                  <p className="mt-1 text-body-sm text-subtle">{column.caption}</p>
                </div>
              );
            })}
          </div>

          {whyRows.map((row) => (
            <div key={row.topic} className={cn(grid, "border-t border-border")}>
              <p className="col-span-2 px-4 pt-4 font-mono text-code uppercase text-subtle sm:px-6 md:col-span-1 md:py-5">
                {row.topic}
              </p>
              {whyColumns.map((column) => {
                const Icon = icons[column.key];
                const reduced = column.key === "reduced";
                return (
                  <div
                    key={column.key}
                    className={cn(
                      "flex gap-2.5 px-4 py-4 sm:gap-3 sm:px-6 md:py-5",
                      reduced ? "border-l border-border" : "bg-surface",
                    )}
                  >
                    <Icon
                      size={20}
                      className={cn("mt-0.5 flex-none", reduced ? "text-accent-ink" : "text-subtle")}
                      aria-hidden
                    />
                    <p className={cn("text-pretty text-body-sm sm:text-body", reduced ? "text-ink" : "text-muted")}>
                      <span className="sr-only">{column.title}: </span>
                      {row[column.key]}
                    </p>
                  </div>
                );
              })}
            </div>
          ))}

          <div className="flex flex-col gap-3 border-t border-border px-4 py-4 sm:px-6 md:flex-row md:items-center md:justify-between md:gap-8">
            <p className="flex gap-2.5 text-body-sm text-muted">
              <StarsIcon size={18} className="mt-0.5 flex-none text-accent-ink" aria-hidden />
              {whySection.ai}
            </p>
            <Link
              href={whySection.more.href}
              className="inline-flex flex-none items-center gap-1.5 text-label text-ink hover:text-accent-ink"
            >
              {whySection.more.label}
              <ArrowRightIcon size={14} aria-hidden />
            </Link>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}
