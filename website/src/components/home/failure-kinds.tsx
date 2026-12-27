"use client";

import {
  AltArrowDownIcon,
  ArrowRightIcon,
  BugIcon,
  ClockCircleIcon,
  FolderIcon,
  CodeFileIcon,
  LayersIcon,
  TestTubeIcon,
} from "@solar-icons/react/linear";
import { motion, useReducedMotion } from "framer-motion";
import Link from "next/link";
import type { ReactNode } from "react";

import { FeatureTabs } from "@/components/home/feature-tabs";
import { exampleResults } from "@/data/examples";
import { failureKinds, failuresSection } from "@/data/failures";
import { units, words } from "@/data/ui";
import type { FailureKind } from "@/types/failures";
import { CopyButton } from "@/components/ui/copy-button";
import { Container } from "@/components/ui/container";
import { RichText } from "@/components/ui/rich-text";
import { SectionIntro } from "@/components/ui/section-heading";
import { FileStack } from "@/components/illustrations/file-stack";
import type { ExampleResult } from "@/types/examples";
import { cn } from "@/lib/cn";
import { count, fill, reduction } from "@/lib/format";

const icons: Record<FailureKind["id"], typeof BugIcon> = {
  diagnostic: CodeFileIcon,
  run: BugIcon,
  python: CodeFileIcon,
  test: TestTubeIcon,
  build: LayersIcon,
};

export function FailureKinds() {
  return (
    <section id="failures" aria-labelledby="failures-title" className="py-section">
      <Container>
        <SectionIntro
          id="failures-title"
          eyebrow={failuresSection.eyebrow}
          title={failuresSection.title}
          underlineLast={2}
        >
          <RichText text={failuresSection.intro} />
          <span className="hidden md:inline"> {failuresSection.previewIntro}</span>
        </SectionIntro>
        <FailureCards />
        <FeatureTabs section={failuresSection} items={failureKinds} icons={icons}>
          {(kind) => <Example kind={kind} />}
        </FeatureTabs>
      </Container>
    </section>
  );
}

function FailureCards() {
  return (
    <div className="mt-8 grid gap-3 md:hidden">
      {failureKinds.map((kind, index) => {
        const Icon = icons[kind.id];
        return (
          <details
            key={kind.id}
            name="failure-kind"
            open={index === 0}
            className="group rounded-xl border border-border bg-panel open:border-accent-line"
          >
            <summary className="flex min-h-14 cursor-pointer list-none items-center gap-1.5 rounded-xl px-3 py-3 min-[360px]:gap-2.5 min-[360px]:px-4 [&::-webkit-details-marker]:hidden">
              <Icon size={20} aria-hidden className="shrink-0 text-muted group-open:text-accent-ink" />
              <span className="flex flex-1 flex-wrap items-center justify-between gap-x-2">
                <span className="text-label font-semibold min-[360px]:text-label-lg">{kind.title}</span>
                <code className="font-mono text-code text-muted group-open:text-accent-ink max-[360px]:text-[11px]">
                  {kind.option.split(" ")[0]}
                </code>
              </span>
              <AltArrowDownIcon size={18} aria-hidden className="shrink-0 text-muted group-open:rotate-180 motion-safe:transition-transform" />
            </summary>
            <div className="pr-4 pb-1.5 pl-[38px] min-[360px]:pl-[46px]">
              <p className="text-pretty text-body-sm leading-relaxed text-muted">{kind.description}</p>
              <pre className="mt-3 whitespace-pre-wrap rounded-lg bg-terminal p-3 font-mono text-xs leading-relaxed text-terminal-text [overflow-wrap:anywhere]">
                {kind.command}{"\n\n"}
                <span className="text-terminal-error">{kind.output}</span>
              </pre>
              <Link href={kind.href} className="inline-flex min-h-11 items-center gap-1.5 text-label text-ink hover:text-accent-ink">
                {failuresSection.docs}
                <span className="sr-only"> {kind.title}</span>
                <ArrowRightIcon size={16} aria-hidden />
              </Link>
            </div>
          </details>
        );
      })}
    </div>
  );
}

const examples = failureKinds.map((kind) => {
  const result = exampleResults.find((item) => item.name === kind.example);
  if (!result) throw new Error(`Missing measured example: ${kind.example}`);
  const [start, end] = kind.command.split(kind.option);
  return { kind, result, start, end };
});

/** Overlap the examples so the longest one sets the height even while hidden. */
function Crossfade({ active, children, className }: {
  active: FailureKind;
  children: (example: (typeof examples)[number]) => ReactNode;
  className?: string;
}) {
  const reduceMotion = useReducedMotion();
  return (
    <div className={cn("grid min-w-0", className)}>
      {examples.map((example) => {
        const selected = example.kind.id === active.id;
        return (
          <motion.div
            key={example.kind.id}
            inert={!selected}
            initial={false}
            animate={{ opacity: selected ? 1 : 0 }}
            transition={reduceMotion ? { duration: 0 } : { type: "spring", stiffness: 784, damping: 56 }}
            className="col-start-1 row-start-1 min-w-0"
          >
            {children(example)}
          </motion.div>
        );
      })}
    </div>
  );
}

function Example({ kind }: { kind: FailureKind }) {
  return (
    <div className="grid lg:grid-cols-[minmax(0,9fr)_minmax(0,11fr)]">
      <figure className="relative flex items-center justify-center overflow-hidden border-b border-border py-6 sm:py-9 lg:border-r lg:border-b-0">
        <div
          aria-hidden
          className="absolute inset-0 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:14px_14px] opacity-60 [mask-image:linear-gradient(transparent_5%,black_45%,transparent_90%)]"
        />
        <Crossfade active={kind} className="relative w-full max-w-[480px]">
          {({ result }) => (
            <div className="grid grid-cols-[1fr_auto_1fr] items-center gap-2 px-3 sm:gap-3 sm:px-5 lg:gap-2 lg:px-3">
              <Size label={words.before} size={result.before} />
              <div className="flex -translate-y-4 flex-col items-center gap-1.5">
                <span className="font-mono text-[14px] font-semibold text-accent-ink sm:text-[18px]">
                  −{reduction(result.before.lines, result.after.lines)}%
                  <span className="sr-only"> {units.line[1]}</span>
                </span>
                <svg viewBox="0 0 74 16" aria-hidden className="w-12 stroke-muted sm:w-16 lg:w-12 xl:w-16" fill="none" strokeWidth="1.5">
                  <path d="M1 8h70" strokeDasharray="4 4" />
                  <path d="m64 1 8 7-8 7" />
                </svg>
              </div>
              <Size label={words.after} size={result.after} reduced />
            </div>
          )}
        </Crossfade>
      </figure>

      <div className="flex min-w-0 flex-col p-4 sm:p-6 xl:p-7">
        <div className="overflow-hidden rounded-lg bg-terminal">
          <div className="flex items-center gap-2 border-b border-terminal-line py-2 pr-2 pl-4 font-mono text-code text-terminal-text">
            <FolderIcon size={17} className="text-terminal-muted" aria-hidden />
            <Crossfade active={kind} className="flex-1">
              {({ kind }) => fill(failuresSection.folder, { name: kind.example })}
            </Crossfade>
            <CopyButton key={kind.id} text={kind.command} tone="dark" />
          </div>
          <Crossfade active={kind}>
            {({ kind, start, end }) => (
              <pre className="whitespace-pre-wrap px-4 py-5 font-mono text-[12px] leading-[1.7] [overflow-wrap:anywhere] sm:text-[length:calc(0.8125*var(--card-unit))]">
                <span aria-hidden className="text-accent">$ </span>
                <code className="text-white">
                  {start.trimEnd()}{" "}
                  <span className="inline-block max-w-full align-top text-accent">{kind.option}</span>{" "}
                  <span className="inline-block max-w-full align-top">{end.trimStart()}</span>
                </code>
                {"\n\n"}
                <span className="text-terminal-error">{kind.output}</span>
              </pre>
            )}
          </Crossfade>
        </div>
        <div className="flex-1 py-5">
          <h3 className="text-label-lg">{failuresSection.keeps}</h3>
          <Crossfade active={kind}>
            {({ kind, result }) => (
              <p className="mt-1 text-pretty text-body-sm text-muted">
                {kind.description}
                {result.note && <span className="block">{result.note[0].toUpperCase() + result.note.slice(1)}.</span>}
              </p>
            )}
          </Crossfade>
        </div>
        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-border pt-4 text-body-sm">
          <div className="flex items-center gap-1.5 text-muted">
            <ClockCircleIcon size={17} aria-hidden />
            <Crossfade active={kind}>
              {({ result }) => fill(failuresSection.took, { seconds: result.seconds })}
            </Crossfade>
          </div>
          <Link
            href={kind.href}
            className="group inline-flex items-center gap-1.5 text-label text-ink hover:text-accent-ink"
          >
            {failuresSection.docs}
            <ArrowRightIcon size={16} className="transition-transform motion-safe:group-hover:translate-x-1" aria-hidden />
          </Link>
        </div>
      </div>
    </div>
  );
}

function Size({ label, size, reduced = false }: {
  label: string;
  size: ExampleResult["before"];
  reduced?: boolean;
}) {
  return (
    <div className="flex min-w-0 flex-col items-center text-center">
      <span className="font-mono text-code uppercase text-muted">{label}</span>
      <div className="my-3 flex w-full justify-center sm:my-5">
        <FileStack files={size.files} reduced={reduced} />
      </div>
      <p className="font-display text-[26px] leading-tight font-semibold tracking-tight tabular-nums sm:text-[32px] xl:text-[36px]">
        {size.lines} <span className="font-sans text-body-sm font-normal tracking-normal text-muted">{units.line[1]}</span>
      </p>
      <p className="mt-1 text-body-sm text-muted">{count(size.files, units.file)}</p>
    </div>
  );
}
