import { ArrowRightIcon, BugIcon, CheckIcon, CloseIcon, StarsIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { Reveal } from "@/components/motion/reveal";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { whyColumns, whyRows, whySection } from "@/data/why";
import { cn } from "@/lib/cn";

/** A hand-written example and a reduced file with its original bug. */
function ExampleArt({ reduced }: { reduced: boolean }) {
  return (
    <svg
      viewBox="0 0 64 64"
      fill="none"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
      className="size-12 flex-none lg:size-16"
    >
      <g transform={reduced ? undefined : "rotate(-9 26 32)"} className={reduced ? "stroke-ink" : "stroke-muted"}>
        <path d="M10 5h24l12 12v37q0 4-4 4H10q-4 0-4-4V9q0-4 4-4Z" className="fill-panel" />
        <path d="M34 5v12h12M14 20h10M14 27h22M14 41h13M14 48h9" />
        <path d="M18 34h15" className={reduced ? "stroke-accent" : ""} strokeWidth="2.5" />
      </g>
      {reduced ? (
        <>
          <circle cx="47" cy="44" r="15" className="fill-accent stroke-on-accent" />
          <svg x="37" y="34" width="20" height="20" viewBox="0 0 24 24">
            <BugIcon size={24} className="text-on-accent" />
          </svg>
        </>
      ) : (
        <g transform="rotate(37 46 38)" className="stroke-muted">
          <path d="M41 21q0-3 3-3h4q3 0 3 3v31l-5 9-5-9Z" className="fill-surface" />
          <path d="M41 25h10M41 52h10M46 25v27" />
        </g>
      )}
    </svg>
  );
}

// On phones, the row heading spans both approaches.
const rowLayout = "grid grid-cols-2 gap-x-4 sm:gap-x-8 md:grid-cols-[8rem_1fr_1fr] lg:grid-cols-[10rem_1fr_1fr] lg:gap-x-12";

export function WhyRepro() {
  return (
    <section id="why-repro" aria-labelledby="why-title" className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro id="why-title" eyebrow={whySection.eyebrow} title={whySection.title}>
            {whySection.intro}
          </SectionIntro>
        </Reveal>

        <Reveal delay={0.1} className="mx-auto mt-12 max-w-5xl lg:mt-16">
          <table aria-labelledby="why-title" className="block w-full text-left">
            <thead className="block">
              <tr className={cn(rowLayout, "items-start pb-6")}>
                <td className="max-md:sr-only" />
                {whyColumns.map((column) => (
                  <th key={column.key} scope="col" className="flex flex-col gap-3 font-normal sm:flex-row sm:items-center lg:gap-4">
                    <ExampleArt reduced={column.key === "reduced"} />
                    <div>
                      <p className="text-balance font-display text-[18px] leading-tight font-semibold tracking-tight max-sm:max-w-[8em] lg:text-[23px]">
                        {column.title}
                      </p>
                      <p className="mt-1.5 text-pretty text-body-sm text-muted">{column.caption}</p>
                    </div>
                  </th>
                ))}
              </tr>
            </thead>
            <tbody className="block border-y border-border-strong divide-y divide-border">
              {whyRows.map((row) => (
                <tr key={row.topic} className={cn(rowLayout, "gap-y-2.5 py-4 md:py-5")}>
                  <th scope="row" className="col-span-2 text-label font-medium text-ink-soft md:col-span-1 md:pt-0.5">
                    {row.topic}
                  </th>
                  {whyColumns.map(({ key }) => {
                    const reduced = key === "reduced";
                    const Mark = reduced ? CheckIcon : CloseIcon;
                    return (
                      <td
                        key={key}
                        className={cn(
                          "flex gap-2 text-pretty text-body-sm sm:gap-3 lg:text-body",
                          reduced ? "text-ink" : "text-muted",
                        )}
                      >
                        <Mark
                          size={18}
                          aria-hidden
                          className={cn(
                            "mt-0.5 flex-none lg:mt-1",
                            reduced ? "rounded-full bg-accent p-0.5 text-on-accent" : "text-muted",
                          )}
                        />
                        {row[key]}
                      </td>
                    );
                  })}
                </tr>
              ))}
            </tbody>
          </table>

          <div className="mt-6 flex flex-col items-start gap-4 md:flex-row md:items-center md:justify-between md:gap-8">
            <p className="flex items-start gap-2.5 text-pretty text-body-sm text-muted">
              <StarsIcon size={18} className="mt-0.5 flex-none text-accent-ink" aria-hidden />
              {whySection.ai}
            </p>
            <Link
              href={whySection.more.href}
              className="group inline-flex flex-none items-center gap-2 text-label text-ink transition-colors hover:text-accent-ink"
            >
              {whySection.more.label}
              <ArrowRightIcon size={16} className="transition-transform motion-safe:group-hover:translate-x-1" aria-hidden />
            </Link>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}
