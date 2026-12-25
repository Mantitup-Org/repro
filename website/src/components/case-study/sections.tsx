import type { ReactNode } from "react";

import { Eyebrow } from "@/components/ui/section-heading";
import { ArrowLink } from "@/components/ui/arrow-link";
import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import { Container } from "@/components/ui/container";
import { RichText } from "@/components/ui/rich-text";
import {
  agentSection,
  closingSection,
  historySection,
  largeSection,
  methodSection,
  reductions,
  reductionsSection,
  storySection,
  storySteps,
  systems,
  systemsSection,
  troubleSection,
} from "@/data/case-study";
import { paper } from "@/data/paper";
import { units } from "@/data/ui";
import { cn } from "@/lib/cn";
import { count } from "@/lib/format";
import { Snippet } from "./snippet";
import { BugExplorer } from "./bug-explorer";

function Section({ id, title, intro, children, className }: {
  id?: string;
  title: string;
  intro?: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <section id={id} className={cn("mt-16 lg:mt-24", className)}>
      <Container>
        <div aria-hidden className="mb-8 h-px bg-border-strong before:block before:h-1 before:w-12 before:-translate-y-px before:rounded-full before:bg-accent sm:mb-10" />
        <h2 className="max-w-[20em] text-balance text-display-mobile sm:text-display">{title}</h2>
        {intro && <p className="mt-4 max-w-2xl text-pretty text-muted sm:text-body-lg">{intro}</p>}
        {children}
      </Container>
    </section>
  );
}

/** One bug, followed from its error to its fix. */
export function Story() {
  return (
    <Section title={storySection.title} intro={storySection.intro}>
      <ol className="mt-10 sm:mt-14">
        {storySteps.map((step, index) => (
          <li
            key={step.title}
            className="relative grid gap-x-10 gap-y-5 pb-12 last:pb-0 sm:pl-16 lg:grid-cols-[minmax(0,4fr)_minmax(0,7fr)] lg:pb-16"
          >
            {index < storySteps.length - 1 && (
              <span aria-hidden className="absolute top-9 bottom-0 left-[17px] hidden sm:block border-l border-dashed border-border-strong" />
            )}
            <span aria-hidden className="absolute top-0 left-0 grid size-9 place-items-center rounded-full bg-accent font-display text-label-lg text-on-accent">
              {index + 1}
            </span>
            <div className="pt-1 max-sm:pl-12">
              <h3 className="text-[20px] leading-snug sm:text-[22px]">{step.title}</h3>
              <p className="mt-2 text-pretty text-muted">
                <RichText text={step.body} />
              </p>
            </div>
            <div className="grid min-w-0 content-start gap-3">
              {step.snippets.map((snippet) => (
                <Snippet key={snippet.title} {...snippet} />
              ))}
            </div>
          </li>
        ))}
      </ol>
    </Section>
  );
}

function time(seconds: number) {
  const minutes = Math.floor(seconds / 60);
  return `${minutes} min ${seconds % 60} s`;
}

const number = new Intl.NumberFormat("en-US");

function Size({ size, strong }: { size: { files: number; lines: number }; strong?: boolean }) {
  return (
    <>
      <span className={cn("block whitespace-nowrap max-sm:text-body-sm", strong ? "font-display text-[20px] font-semibold tracking-tight text-accent-ink max-sm:text-[16px]" : "text-ink-soft")}>
        {number.format(size.lines)} {units.line[1]}
      </span>
      <span className="block text-body-sm text-muted">{count(size.files, units.file)}</span>
    </>
  );
}

export function Reductions() {
  return (
    <Section id="reductions" title={reductionsSection.title} intro={reductionsSection.intro}>
      <BugExplorer />
      <details className="mt-6">
        <summary className="cursor-pointer text-label-lg hover:text-accent-ink">Compare all five reductions</summary>
        <ReductionTable />
      </details>
    </Section>
  );
}

function ReductionTable() {
  const { columns } = reductionsSection;
  return (
    <>
      <table className="mt-5 w-full text-left tabular-nums max-md:block">
        <thead className="border-b border-border-strong text-body-sm text-muted max-md:sr-only">
          <tr>
            {Object.values(columns).map((label) => (
              <th key={label} scope="col" className="py-3 pr-6 font-normal last:pr-0 last:text-right">
                {label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-border-strong border-b border-border-strong max-md:block max-md:border-t">
          {reductions.map((item) => (
            <tr key={item.error} className="max-md:grid max-md:grid-cols-[1fr_1fr_auto] max-md:gap-x-2 max-md:gap-y-3 max-md:py-5 md:[&>*]:py-5 md:[&>*]:pr-6">
              <th scope="row" className="font-normal max-md:col-span-full md:w-1/2">
                <span className="block text-label-lg">{item.kind}</span>
                <span className="mt-1 block font-mono text-[13px] leading-normal text-muted [overflow-wrap:anywhere]">{item.error}</span>
              </th>
              <td>
                <span className="block text-body-sm text-muted md:hidden">{columns.before}</span>
                <Size size={item.before} />
              </td>
              <td>
                <span className="block text-body-sm text-muted md:hidden">{columns.after}</span>
                <Size size={item.after} strong />
              </td>
              <td className="whitespace-nowrap text-right text-ink-soft max-sm:text-body-sm md:!pr-0">
                <span className="block text-body-sm text-muted md:hidden">{columns.time}</span>
                {time(item.seconds)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="mt-4 text-body-sm text-muted">{reductionsSection.footnote}</p>
    </>
  );
}

const dotStyles = {
  bisect: "bg-accent",
  dependencies: "border-[3px] border-accent bg-panel",
  missed: "border-2 border-dashed border-muted",
};

/** One dot for each planted bug, by how its cause was found. */
export function History() {
  const { outcomes } = historySection;
  return (
    <Section title={historySection.title} intro={historySection.intro}>
      <div className="mt-10 grid items-center gap-10 lg:grid-cols-[minmax(0,6fr)_minmax(0,5fr)] lg:gap-16">
        <div role="img" aria-label={historySection.label} className="grid grid-cols-10 gap-2 sm:gap-3">
          {outcomes.flatMap((outcome) =>
            Array.from({ length: outcome.count }, (_, index) => (
              <span key={`${outcome.id}-${index}`} className={cn("aspect-square w-full rounded-full", dotStyles[outcome.id])} />
            )),
          )}
        </div>
        <dl className="space-y-6">
          {outcomes.map((outcome) => (
            <div key={outcome.id} className="grid grid-cols-[1.5rem_1fr] gap-x-4">
              <dt className="contents">
                <span aria-hidden className={cn("mt-0.5 size-5 rounded-full", dotStyles[outcome.id])} />
                <span className="text-label-lg">
                  {outcome.count} · <RichText text={outcome.title} />
                </span>
              </dt>
              <dd className="col-start-2 mt-1 text-pretty text-body-sm text-muted sm:text-body">{outcome.body}</dd>
            </div>
          ))}
        </dl>
      </div>
    </Section>
  );
}

export function Trouble() {
  return (
    <Section title={troubleSection.title}>
      <ul className="mt-8 grid gap-x-10 gap-y-8 md:grid-cols-3">
        {troubleSection.items.map((item) => (
          <li key={item.title} className="border-t border-border-strong pt-4">
            <h3 className="text-label-lg">{item.title}</h3>
            <p className="mt-2 text-pretty text-body-sm text-muted sm:text-body">
              <RichText text={item.body} />
            </p>
          </li>
        ))}
      </ul>
    </Section>
  );
}

const systemColumns = "grid gap-x-8 gap-y-3 md:grid-cols-2 lg:grid-cols-[minmax(0,4fr)_minmax(0,4fr)_minmax(0,5fr)] lg:gap-y-1";

export function Systems() {
  const { columns } = systemsSection;
  return (
    <Section title={systemsSection.title} intro={systemsSection.intro}>
      <div className="mt-10 border-y border-border-strong">
        {/* Wide screens name the columns once. Narrow ones repeat the names in each row. */}
        <div aria-hidden className={cn(systemColumns, "border-b border-border py-3 text-label text-muted max-lg:hidden")}>
          <span className="col-start-2">{columns.problem}</span>
          <span>{columns.help}</span>
        </div>
        <ul className="divide-y divide-border-strong">
          {systems.map((system) => (
            <li key={system.title} className={cn(systemColumns, "pt-6 pb-4 lg:grid-rows-[auto_1fr] lg:pb-5")}>
              <h3 className="text-balance text-[20px] leading-snug md:max-lg:col-span-full lg:row-start-1">{system.title}</h3>
              <div className="lg:row-span-2">
                <h4 className="mb-1 font-sans text-label text-muted lg:sr-only">{columns.problem}</h4>
                <p className="text-pretty text-ink-soft">{system.problem}</p>
              </div>
              <div className="lg:row-span-2">
                <h4 className="mb-1 font-sans text-label text-muted lg:sr-only">{columns.help}</h4>
                <p className="text-pretty text-ink-soft">{system.help}</p>
                <p className="mt-2 text-body-sm text-muted">
                  <RichText text={system.proof} />
                </p>
              </div>
              <div className="max-lg:-mt-2 lg:col-start-1 lg:row-start-2">
                <ArrowLink {...system.link} />
              </div>
            </li>
          ))}
        </ul>
      </div>
    </Section>
  );
}

export function LargeCodebases() {
  return (
    <Section title={largeSection.title} intro={largeSection.intro}>
      <div className="mt-10 grid gap-x-10 gap-y-9 md:grid-cols-3">
        {largeSection.lists.map((list) => (
          <div key={list.id}>
            <h3 className="text-[20px] leading-snug">{list.title}</h3>
            <ul className="mt-3 divide-y divide-border-strong border-t border-border-strong">
              {list.items.map((item) => (
                <li key={item} className="py-3 text-pretty text-body-sm text-ink-soft sm:text-body">
                  <RichText text={item} />
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
      <div className="mt-4">
        <ArrowLink {...largeSection.more} />
      </div>
    </Section>
  );
}

export function Agents() {
  const { before, after } = agentSection;
  return (
    <Section title={agentSection.title}>
      <div className="mt-6 grid gap-10 lg:grid-cols-[minmax(0,6fr)_minmax(0,5fr)] lg:gap-16">
        <div>
          {agentSection.body.map((paragraph) => (
            <p key={paragraph} className="mb-4 max-w-2xl text-pretty text-ink-soft sm:text-body-lg">{paragraph}</p>
          ))}
          <ArrowLink {...agentSection.link} />
        </div>
        <div className="card-scale self-start rounded-xl bg-terminal p-6 text-terminal-text sm:p-8 dark:border dark:border-terminal-line">
          <dl className="flex items-end justify-between gap-6">
            {[before, after].map((item, index) => (
              <div key={item.label} className="flex flex-col-reverse">
                <dt className="mt-1 text-body-sm text-terminal-muted">{item.label}</dt>
                <dd className={cn("font-display text-[clamp(36px,9vw,56px)] font-semibold leading-none tracking-tight", index === 1 && "text-accent")}>
                  {item.value}
                </dd>
              </div>
            ))}
          </dl>
          <p className="mt-6 border-t border-terminal-line pt-4 text-pretty text-body-sm text-terminal-muted">{agentSection.note}</p>
        </div>
      </div>
    </Section>
  );
}

/** Link to the report without repeating its full abstract. */
export function PaperPreview() {
  return (
    <section className="mt-16 lg:mt-24" aria-labelledby="paper-title">
      <Container>
        <div className="card-scale relative isolate grid items-center gap-7 overflow-hidden rounded-xl border border-border bg-panel p-6 sm:p-10 lg:grid-cols-[1fr_auto] lg:gap-12 lg:p-12">
          <div aria-hidden className="absolute inset-0 -z-10 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:16px_16px] opacity-60 [mask-image:linear-gradient(to_left,black,transparent_45%)]" />
          <div>
            <Eyebrow>{paper.eyebrow} · {paper.date}</Eyebrow>
            <h2 id="paper-title" className="mt-4 max-w-[20em] text-balance text-headline-mobile sm:text-headline">
              {paper.title}
            </h2>
            <p className="mt-4 text-body-sm text-muted">{paper.byline} · {paper.status}</p>
          </div>
          <ButtonLink href={paper.href} className="justify-self-start">
            {paper.read}
          </ButtonLink>
        </div>
      </Container>
    </section>
  );
}

export function Closing() {
  return (
    <Section title={closingSection.title} intro={closingSection.body} className="pb-20 lg:pb-28">
      <div className="mt-7 flex flex-wrap items-center gap-x-6 gap-y-3">
        <Command command={closingSection.command} />
        <ArrowLink {...closingSection.link} />
      </div>
      <div className="mt-16 max-w-3xl border-t border-border-strong pt-5 text-body-sm text-muted">
        <h2 className="text-label">{methodSection.title}</h2>
        <p className="mt-1 text-pretty">{methodSection.body}</p>
      </div>
    </Section>
  );
}
