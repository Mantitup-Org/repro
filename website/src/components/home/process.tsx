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
import { useMotionValueEvent, useScroll } from "framer-motion";
import Link from "next/link";
import { type ReactNode, useEffect, useRef, useState } from "react";

import {
  processChecks,
  processError,
  processFiles,
  processResult,
  processSteps,
  processSection,
} from "@/data/process";
import { processArt } from "@/components/illustrations/process";
import { units } from "@/data/ui";
import { count as formatCount, fill } from "@/lib/format";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";
import { cn } from "@/lib/cn";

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
  const [manual, setManual] = useState<number | null>(null);
  useMotionValueEvent(scrollYProgress, "change", setProgress);

  const count = processSteps.length;
  // In landscape on a phone the stage is taller than the viewport.
  // Let it scroll normally and use the step buttons to play each result.
  useEffect(() => {
    const short = window.matchMedia("(max-height: 599px)");
    function sync() {
      const initial = location.hash === "#verification" ? count - 1 : 0;
      setManual(short.matches ? initial : null);
    }
    sync();
    short.addEventListener("change", sync);
    window.addEventListener("hashchange", sync);
    return () => {
      short.removeEventListener("change", sync);
      window.removeEventListener("hashchange", sync);
    };
  }, [count]);

  const position = manual === null ? progress * count : manual + 0.9;
  const active = Math.min(count - 1, Math.floor(position));
  const within = clamp(position - active);
  const left = remaining(active, within);
  const step = processSteps[active];

  function jump(index: number) {
    if (manual !== null) {
      setManual(index);
      return;
    }
    const el = track.current;
    if (!el) return;
    // Land near the end of the step, with its decisions already visible.
    const start = window.scrollY + el.getBoundingClientRect().top;
    const distance = el.offsetHeight - window.innerHeight;
    window.scrollTo({ top: start + distance * ((index + 0.9) / count), behavior: "instant" });
  }

  return (
    <section id="process" aria-labelledby="process-title" className="pt-20 lg:pt-28">
      <Container>
        <Reveal>
          <SectionIntro id="process-title" eyebrow={processSection.eyebrow} title={processSection.title}>
            {processSection.intro}
          </SectionIntro>
          <div id="why-repro" className="mt-4 text-center">
            <Link href="/docs/why-repro" className="text-label text-ink-soft underline decoration-accent underline-offset-4 hover:text-accent-ink">
              {processSection.more}
            </Link>
          </div>
        </Reveal>
        <ol className="sr-only">
          {processSteps.map((item) => (
            <li key={item.title}>
              {item.title}. {item.body}
            </li>
          ))}
        </ol>
      </Container>

      <div ref={track} className="relative mt-8 [@media(min-height:600px)]:h-[400vh]">
        <span id="verification" className="sr-only absolute top-0 [@media(min-height:600px)]:top-[calc(100%-100vh)]" />
        <div className="flex flex-col justify-center [@media(min-height:600px)]:sticky [@media(min-height:600px)]:top-(--header-height) [@media(min-height:600px)]:h-[calc(100svh-var(--header-height))]">
          <Container>
            <ol aria-label={processSection.steps} className="grid grid-cols-4 gap-2 sm:gap-5 lg:gap-8">
              {processSteps.map((item, index) => {
                const Art = processArt[index];
                return (
                  <li key={item.title}>
                    <button
                      type="button"
                      aria-pressed={index === active}
                      aria-controls="process-stage"
                      onClick={() => jump(index)}
                      className={cn(
                        "group flex w-full flex-col items-center gap-1 py-2 sm:flex-row sm:justify-center sm:gap-3 sm:pb-4 lg:gap-5",
                        index === active ? "text-ink" : "text-muted hover:text-ink",
                      )}
                    >
                      <span className={cn(
                        "h-10 transition-all duration-300 motion-safe:group-hover:-translate-y-1 sm:h-12 lg:h-[74px] short:h-14",
                        index !== active && "opacity-65 grayscale group-hover:opacity-100 group-hover:grayscale-0",
                      )}>
                        <Art />
                      </span>
                      <span className="text-left">
                        <span className={cn("hidden font-mono text-code sm:block", index === active && "text-accent-ink")}>
                          {String(index + 1).padStart(2, "0")}
                        </span>
                        <span className="font-display text-[13px] font-medium sm:text-[18px] lg:text-[22px]">{item.line}</span>
                      </span>
                    </button>
                    <div className="h-0.5 bg-border">
                      <div className="h-full origin-left bg-accent" style={{ transform: `scaleX(${clamp(position - index)})` }} />
                    </div>
                  </li>
                );
              })}
            </ol>

            <div id="process-stage" className="mt-5 grid gap-3 md:mt-10 md:grid-cols-[minmax(0,4fr)_minmax(0,7fr)] md:items-center md:gap-10 lg:mt-14 lg:gap-20 short:mt-8">
              <div>
                <div className="grid">
                  {processSteps.map((item) => (
                    <div key={item.title} className={cn("col-start-1 row-start-1", item !== step && "invisible")}>
                      <h3 className="text-[21px] leading-tight sm:text-[27px] lg:text-[32px]">{item.title}</h3>
                      <p className="mt-2 text-body-sm text-muted md:mt-4 md:text-body lg:text-body-lg">{item.body}</p>
                    </div>
                  ))}
                </div>
                <div className="mt-5 hidden grid-cols-2 gap-6 md:grid">
                  <Meter label={processSection.meters.files} value={left.files} total={totalFiles} />
                  <Meter label={processSection.meters.lines} value={left.lines} total={totalLines} />
                </div>
              </div>
              <div className="flex h-[clamp(300px,47svh,400px)] min-w-0 flex-col md:h-[clamp(340px,51svh,475px)]">
                <div className="flex items-center gap-2 border-b border-border-strong pb-2 font-mono text-[11px] sm:text-code md:pb-4">
                  <FolderCodeIcon size={19} className="shrink-0 text-accent-ink" aria-hidden />
                  {active === 3 ? processResult.folder : processSection.project}
                  <span className="ml-auto hidden text-muted md:inline">
                    {processSection.states[active < 2 ? "files" : active === 2 ? "checks" : "result"]}
                  </span>
                  <span className="ml-auto text-muted md:hidden">
                    {formatCount(left.files, units.file)} · {formatCount(left.lines, units.line)}
                  </span>
                </div>
                {active < 2 && <FileView removed={left.removed} runs={active === 1 || within > 0.6 ? 2 : within > 0.2 ? 1 : 0} />}
                {active === 2 && <CheckView within={within} />}
                {active === 3 && <ResultView within={within} />}
              </div>
            </div>
            <p aria-hidden className={cn(
              "mt-7 hidden items-center justify-center gap-2 text-body-sm text-muted [@media(min-height:760px)]:flex",
              progress >= 0.97 && "invisible",
            )}>
              {processSection.keepScrolling} <AltArrowDownIcon size={16} />
            </p>
          </Container>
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
        <div
          className="h-full origin-left bg-accent motion-safe:transition-transform"
          style={{ transform: `scaleX(${value / total})` }}
        />
      </div>
    </div>
  );
}

const longestFile = Math.max(...processFiles.map((file) => file.lines));

function FileView({ removed, runs }: { removed: number; runs: number }) {
  return (
    <>
      <div className="flex items-center gap-3 py-2 text-[12px] sm:gap-6 sm:py-3 sm:text-body-sm">
        {[1, 2].map((run) => (
          <span key={run} className={cn("flex items-center gap-1", run > runs && "text-muted")}>
            <CheckIcon size={15} className={run <= runs ? "text-success" : "text-subtle"} aria-hidden />
            {fill(processSection.run, { run })}
          </span>
        ))}
        <span className={cn("ml-auto text-success", runs !== 2 && "invisible")}>{processSection.agree}</span>
      </div>
      <ul className="flex min-h-0 flex-1 flex-col font-mono text-[11px] sm:text-code">
        {processFiles.map((file, index) => {
          const gone = index < removed;
          return (
            <li
              key={file.path}
              className={cn(
                "flex flex-1 items-center gap-2 sm:gap-3",
                file.failing ? "order-first text-ink" : gone ? "text-subtle" : "text-ink-soft",
              )}
            >
              <CodeFileIcon size={14} aria-hidden className={file.failing ? "text-danger" : "text-subtle"} />
              <span className={cn("w-[43%] shrink-0 truncate", gone && "line-through")}>
                <span className="hidden lg:inline">{file.path.slice(0, file.path.lastIndexOf("/") + 1)}</span>
                {file.path.split("/").pop()}
              </span>
              <span className="flex-1">
                {file.failing ? (
                  <span className="text-danger">{processSection.error}</span>
                ) : (
                  <span
                    className="block h-1.5 origin-left rounded-full bg-accent/80 motion-safe:transition-transform motion-safe:duration-300"
                    style={{ transform: `scaleX(${gone ? 0 : file.lines / longestFile})` }}
                  />
                )}
              </span>
              <span className="w-5 text-right">{gone ? "—" : file.lines}</span>
            </li>
          );
        })}
      </ul>
    </>
  );
}

function CheckView({ within }: { within: number }) {
  const shown = Math.max(1, Math.ceil(within * processChecks.length));
  return (
    <>
      <p className="py-2 font-mono text-[11px] text-muted md:py-4 md:text-code">
        {processSection.target} <span className="text-danger">{processError}</span>
      </p>
      <ul className="grid flex-1 grid-rows-5 divide-y divide-border">
        {processChecks.map((check, index) => (
          <li key={check.change} className="flex items-center justify-between gap-2">
            <span className="text-[13px] leading-tight lg:text-body">{check.change}</span>
            <span className={cn("flex shrink-0 flex-col items-end lg:flex-row lg:items-center lg:gap-4", index >= shown && "invisible")}>
              <span className="font-mono text-[11px] text-muted lg:text-code">{check.result}</span>
              <span className={cn("flex w-[70px] items-center justify-end gap-1 text-[13px] lg:text-label", check.kept && "text-success")}>
                {check.kept ? <CheckIcon size={15} aria-hidden /> : <CloseIcon size={15} aria-hidden />}
                {check.kept ? processSection.kept : processSection.undone}
              </span>
            </span>
          </li>
        ))}
      </ul>
    </>
  );
}

function ResultView({ within }: { within: number }) {
  const rows: { icon: ReactNode; title: string; detail: string }[] = [
    {
      icon: <CodeFileIcon size={21} />,
      title: processResult.file,
      detail: fill(processSection.result.file, { lines: processResult.lines }),
    },
    {
      icon: <BoxIcon size={21} />,
      title: processSection.result.packages,
      detail: fill(processSection.result.removed, { packages: processResult.removed.join(", ") }),
    },
    {
      icon: <DocumentTextIcon size={21} />,
      title: processSection.result.readme,
      detail: processSection.result.readmeDetail,
    },
  ];
  const shown = Math.max(1, Math.ceil(within * (rows.length + 1)));
  return (
    <div className="flex flex-1 flex-col divide-y divide-border">
      {rows.map((row, index) => (
        <div key={row.title} className={cn("flex flex-1 items-center gap-3 lg:gap-5", index >= shown && "invisible")}>
          <span className="shrink-0 text-accent-ink" aria-hidden>{row.icon}</span>
          <div>
            <p className="font-mono text-[11px] sm:text-[13px]">{row.title}</p>
            <p className="mt-1 text-[13px] leading-snug text-muted lg:text-body-sm">{row.detail}</p>
          </div>
        </div>
      ))}
      <div className={cn("flex items-center gap-3 pt-4 text-label text-success lg:gap-5 lg:pt-6", shown <= rows.length && "invisible")}>
        <ShieldCheckIcon size={22} aria-hidden className="shrink-0" />
        {processSection.result.verified}
      </div>
    </div>
  );
}
