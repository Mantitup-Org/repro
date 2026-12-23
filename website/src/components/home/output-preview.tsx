"use client";

import {
  AltArrowRightIcon,
  BoxIcon,
  CodeFileIcon,
  DangerTriangleIcon,
  DocumentTextIcon,
  FolderIcon,
  FolderOpenIcon,
  LockIcon,
  SettingsIcon,
  ShieldCheckIcon,
} from "@solar-icons/react/linear";
import { AnimatePresence, motion } from "framer-motion";
import { Fragment, type RefObject, useEffect, useRef, useState } from "react";

import { outputFiles, outputFolder, outputPoints, outputSection } from "@/data/output";
import { RichText } from "@/components/ui/rich-text";
import { units } from "@/data/ui";
import { count, fill } from "@/lib/format";
import type { OutputFile, OutputProblem } from "@/types/output";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";
import { cn } from "@/lib/cn";
import { ease } from "@/lib/motion";

function iconFor(path: string) {
  if (path.endsWith(".md")) return DocumentTextIcon;
  if (path.endsWith(".ts")) return CodeFileIcon;
  if (path.startsWith("package")) return BoxIcon;
  return SettingsIcon;
}

/** The folder Repro writes, as a small file browser with the real files. */
export function OutputPreview() {
  const [point, setPoint] = useState<number | null>(0);
  const [path, setPath] = useState(outputPoints[0].file);
  const viewer = useRef<HTMLDivElement>(null);

  const file = outputFiles.find((item) => item.path === path) ?? outputFiles[0];
  const highlight = point === null ? [] : outputPoints[point].highlight;

  const choosePoint = (index: number) => {
    setPoint(index);
    setPath(outputPoints[index].file);
  };
  const chooseFile = (next: string) => {
    setPath(next);
    setPoint(null);
  };

  const sources = outputFiles.filter((item) => item.path.startsWith("src/"));
  const rootFiles = outputFiles.filter((item) => !item.path.startsWith("src/"));

  return (
    <section className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro eyebrow={outputSection.eyebrow} title={outputSection.title}>
            {outputSection.intro}
          </SectionIntro>
        </Reveal>

        <Reveal
          delay={0.1}
          className="mt-14 grid gap-10 lg:grid-cols-[minmax(0,4fr)_minmax(0,8fr)] lg:items-stretch"
        >
          <ol className="grid gap-x-8 gap-y-2 sm:grid-cols-2 lg:flex lg:flex-col lg:justify-between lg:gap-0">
            {outputPoints.map((item, index) => {
              const active = index === point;
              return (
                <li key={item.title}>
                  <button
                    type="button"
                    aria-pressed={active}
                    onClick={() => choosePoint(index)}
                    className="group w-full py-4 text-left lg:py-0"
                  >
                    <span className="flex items-center gap-4">
                      <span
                        className={cn(
                          "font-mono text-code transition-colors",
                          active ? "text-accent-ink" : "text-subtle group-hover:text-ink",
                        )}
                      >
                        {String(index + 1).padStart(2, "0")}
                      </span>
                      <span className="relative h-px flex-1 bg-border">
                        {active && (
                          <motion.span
                            layoutId="output-point-line"
                            className="absolute inset-x-0 -top-px h-[2px] bg-accent"
                            transition={{ duration: 0.35, ease }}
                          />
                        )}
                      </span>
                    </span>
                    <span
                      className={cn(
                        "mt-4 block font-display text-[19px] font-medium leading-snug transition-colors",
                        active ? "text-ink" : "text-ink-soft group-hover:text-ink",
                      )}
                    >
                      {item.title}
                    </span>
                    <span className="mt-1.5 block text-body-sm leading-relaxed text-muted">
                      <RichText text={item.body} />
                    </span>
                  </button>
                </li>
              );
            })}
          </ol>

          <div className="overflow-hidden rounded-xl border border-border bg-panel">
            <div className="grid md:grid-cols-[240px_minmax(0,1fr)]">
              <nav
                aria-label={outputSection.treeLabel}
                className="border-b border-border bg-surface p-3 font-mono text-[13px] md:border-b-0 md:border-r"
              >
                <TreeRow depth={0} icon={FolderOpenIcon} label={`${outputFolder.root}/`} strong />
                <TreeRow depth={1} icon={FolderOpenIcon} label={`${outputFolder.name}/`} strong />
                <TreeRow depth={2} icon={FolderOpenIcon} label={outputSection.sourceFolder} strong />
                {sources.map((item) => (
                  <FileRow key={item.path} depth={3} file={item} active={item.path === path} onSelect={chooseFile} />
                ))}
                {rootFiles.map((item) => (
                  <FileRow key={item.path} depth={2} file={item} active={item.path === path} onSelect={chooseFile} />
                ))}
                <TreeRow
                  depth={1}
                  icon={FolderIcon}
                  label={`${outputFolder.other.name}/`}
                  meta={fill(outputSection.otherFiles, { files: outputFolder.other.files })}
                  strong
                />
              </nav>

              <div className="min-w-0">
                <div className="flex h-11 items-center justify-between gap-4 border-b border-border px-4">
                  <p className="flex min-w-0 items-center gap-1.5 truncate font-mono text-code text-muted">
                    <span className="hidden sm:inline">{outputFolder.name}</span>
                    <AltArrowRightIcon size={12} className="hidden flex-none sm:block" aria-hidden />
                    <span className="truncate text-ink">{file.path}</span>
                  </p>
                  <p className="flex-none font-mono text-code text-subtle">
                    {file.before ? (
                      <>
                        <span className="line-through">{file.before}</span>
                        <span className="mx-1">→</span>
                        <span className="text-accent-ink">{file.lines.length}</span> {units.line[1]}
                      </>
                    ) : (
                      count(file.lines.length, units.line)
                    )}
                  </p>
                </div>

                <div ref={viewer} className="relative h-[380px] overflow-x-hidden overflow-y-auto py-3 [scrollbar-width:thin] sm:h-[440px] lg:h-[470px]">
                  <AnimatePresence mode="wait" initial={false}>
                    <FileLines key={file.path} file={file} highlight={highlight} viewer={viewer} />
                  </AnimatePresence>
                </div>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 border-t border-border px-4 py-3 text-body-sm text-muted">
              <p className="flex items-center gap-2.5">
                <LockIcon size={16} className="flex-none text-accent-ink" aria-hidden />
                <span>
                  <RichText text={outputSection.note} />
                </span>
              </p>
              <p className="flex items-center gap-1.5 font-medium text-ink-soft">
                <ShieldCheckIcon size={15} className="flex-none text-success" aria-hidden />
                {outputSection.verified}
              </p>
            </div>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}

function TreeRow({
  depth,
  icon: Icon,
  label,
  meta,
  strong,
}: {
  depth: number;
  icon: typeof FolderIcon;
  label: string;
  meta?: string;
  strong?: boolean;
}) {
  return (
    <div
      className={cn("flex h-8 items-center gap-2 rounded-md px-2", strong ? "text-ink" : "text-muted")}
      style={{ paddingLeft: `${0.5 + depth * 0.9}rem` }}
    >
      <Icon size={16} className="flex-none text-subtle" aria-hidden />
      <span className="truncate">{label}</span>
      {meta && <span className="ml-auto flex-none text-[11px] text-subtle">{meta}</span>}
    </div>
  );
}

function FileRow({
  depth,
  file,
  active,
  onSelect,
}: {
  depth: number;
  file: OutputFile;
  active: boolean;
  onSelect: (path: string) => void;
}) {
  const { path } = file;
  const Icon = iconFor(path);
  return (
    <button
      type="button"
      aria-current={active ? "true" : undefined}
      onClick={() => onSelect(path)}
      className={cn(
        "relative flex h-8 w-full items-center gap-2 rounded-md px-2 text-left transition-colors",
        active ? "text-ink" : "text-muted hover:bg-surface-strong hover:text-ink",
      )}
      style={{ paddingLeft: `${0.5 + depth * 0.9}rem` }}
    >
      {active && (
        <motion.span
          layoutId="output-file"
          className="absolute inset-0 rounded-md border border-border bg-panel"
          transition={{ duration: 0.3, ease }}
        />
      )}
      <Icon
        size={16}
        className={cn("relative flex-none", active ? "text-accent-ink" : "text-subtle")}
        aria-hidden
      />
      <span className="relative truncate">{path.split("/").pop()}</span>
      {file.problem && <span className="relative size-1.5 flex-none rounded-full bg-danger" aria-hidden />}
      {file.before && (
        <span className="relative ml-auto flex-none text-[11px] text-subtle">
          {file.before}→{file.lines.length}
        </span>
      )}
    </button>
  );
}

/** The lines of one file, scrolled so the first highlighted line is in view. */
function FileLines({
  file,
  highlight,
  viewer,
}: {
  file: OutputFile;
  highlight: number[];
  viewer: RefObject<HTMLDivElement | null>;
}) {
  const first = highlight[0];
  const markdown = file.path.endsWith(".md");

  useEffect(() => {
    const box = viewer.current;
    if (!box) return;
    const line = first ? box.querySelector<HTMLElement>(`[data-line="${first}"]`) : null;
    box.scrollTo({ top: line ? Math.max(0, line.offsetTop - 72) : 0, behavior: "smooth" });
  }, [first, viewer]);

  return (
    <motion.pre
      initial={{ opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -6 }}
      transition={{ duration: 0.2, ease }}
      className="font-mono text-[12.5px] leading-[1.75]"
    >
      {file.lines.map((line, index) => {
        const number = index + 1;
        const marked = highlight.includes(number);
        const problem = file.problem?.line === number ? file.problem : undefined;
        return (
          <Fragment key={index}>
            <div
              data-line={number}
              className={cn(
                "grid grid-cols-[3rem_minmax(0,1fr)] border-l-2 pr-4 transition-colors duration-300",
                marked ? "border-accent bg-accent-soft" : "border-transparent",
              )}
            >
              <span className={cn("select-none pr-4 text-right", marked ? "text-accent-ink" : "text-subtle")}>
                {number}
              </span>
              <code className={cn("whitespace-pre-wrap break-words text-ink", markdown && lineTone(line))}>
                {problem ? <Underlined line={line} problem={problem} /> : line || " "}
              </code>
            </div>
            {problem && (
              <div className="grid grid-cols-[3rem_minmax(0,1fr)] border-l-2 border-danger bg-danger/[0.07] py-1.5 pr-4">
                <DangerTriangleIcon size={14} className="mt-[3px] justify-self-end mr-4 text-danger" aria-hidden />
                <p className="min-w-0 whitespace-pre-wrap break-words font-mono text-[12px] leading-relaxed text-ink-soft">
                  <span className="sr-only">{outputSection.problem} </span>
                  <span className="mr-2 font-semibold text-danger">{problem.code}</span>
                  {problem.message}
                </p>
              </div>
            )}
            {file.removed
              ?.filter((item) => item.after === number)
              .map((item) => (
                <div
                  key={item.text}
                  className="grid grid-cols-[3rem_minmax(0,1fr)] border-l-2 border-danger/40 bg-danger/[0.05] pr-4"
                >
                  <span className="select-none pr-4 text-right text-danger/80" aria-hidden>
                    −
                  </span>
                  <code className="whitespace-pre-wrap break-words text-subtle">
                    {/^\s*/.exec(item.text)?.[0]}
                    <del className="decoration-danger/60">
                      <span className="sr-only">{outputSection.removed} </span>
                      {item.text.trimStart()}
                    </del>
                  </code>
                </div>
              ))}
          </Fragment>
        );
      })}
    </motion.pre>
  );
}

/** Headings and code fences in a README, told apart without a full renderer. */
function lineTone(line: string) {
  if (line.startsWith("#")) return "font-semibold";
  if (line.startsWith("```")) return "text-subtle";
  return undefined;
}

/** A line with the span the compiler points at underlined. */
function Underlined({ line, problem }: { line: string; problem: OutputProblem }) {
  const start = problem.column - 1;
  const end = start + problem.length;
  return (
    <>
      {line.slice(0, start)}
      <span className="underline decoration-danger decoration-wavy decoration-1 underline-offset-[5px]">
        {line.slice(start, end)}
      </span>
      {line.slice(end)}
    </>
  );
}
