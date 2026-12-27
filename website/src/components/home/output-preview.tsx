"use client";

import {
  AltArrowRightIcon,
  BoxIcon,
  CodeFileIcon,
  DocumentTextIcon,
  FolderIcon,
  FolderOpenIcon,
  LockIcon,
  SettingsIcon,
} from "@solar-icons/react/linear";
import { useReducedMotion } from "framer-motion";
import { useLayoutEffect, useRef, useState } from "react";

import { ExamplePicker } from "./example-picker";
import { bookingFiles, bookingPoints } from "@/data/bookings";
import { outputFiles as galleryFiles, outputFolder, outputPoints as galleryPoints, outputSection } from "@/data/output";
import { RichText } from "@/components/ui/rich-text";
import { units } from "@/data/ui";
import { count, fill } from "@/lib/format";
import type { OutputFile } from "@/types/output";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { cn } from "@/lib/cn";
import { ImportMismatch } from "@/components/illustrations/output";

function iconFor(path: string) {
  if (path.endsWith(".md")) return DocumentTextIcon;
  if (path.endsWith(".ts") || path.endsWith(".py")) return CodeFileIcon;
  if (path.startsWith("package")) return BoxIcon;
  return SettingsIcon;
}

/** The folder Repro writes, as a small file browser with the real files. */
export function OutputPreview() {
  const [python, setPython] = useState(true);
  const outputFiles = python ? bookingFiles : galleryFiles;
  const outputPoints = python ? bookingPoints : galleryPoints;
  const root = python ? "bookings-repro" : outputFolder.root;
  const [selection, setSelection] = useState<{ point: number | null; path: string }>({
    point: 0,
    path: outputPoints[0].file,
  });
  const { point, path } = selection;
  const [showFiles, setShowFiles] = useState(false);
  const viewer = useRef<HTMLDivElement>(null);
  const treeToggle = useRef<HTMLButtonElement>(null);
  const reduced = useReducedMotion();
  const file = outputFiles.find((item) => item.path === path) ?? outputFiles[0];
  const highlight = point === null ? [] : outputPoints[point].highlight;
  const first = highlight[0];

  // The last two stops share the README. Scroll inside it without moving the page.
  useLayoutEffect(() => {
    const box = viewer.current;
    if (!box) return;
    const line = box.querySelector<HTMLElement>(`[data-line="${first}"]`);
    const target = () => line ? Math.max(0, line.offsetTop - 64) : 0;
    box.scrollTo({
      top: target(),
      behavior: !reduced && selection.path === "README.md" && first ? "smooth" : "instant",
    });

    // Wrapping changes the vertical position of a line on narrower screens.
    if (!line) return;
    let width = box.clientWidth;
    const resize = new ResizeObserver(() => {
      if (box.clientWidth === width) return;
      width = box.clientWidth;
      box.scrollTo({ top: target(), behavior: "instant" });
    });
    resize.observe(box);
    return () => resize.disconnect();
  }, [selection, first, reduced]);

  function select(next: string, index: number | null = null) {
    setSelection({ point: index, path: next });
    setShowFiles(false);
  }

  function openFile(next: string) {
    if (showFiles) treeToggle.current?.focus({ preventScroll: true });
    select(next);
  }

  const sources = outputFiles.filter((item) => item.path.startsWith("src/"));
  const rootFiles = outputFiles.filter((item) => !item.path.startsWith("src/"));

  return (
    <section id="output" aria-labelledby="output-title" className="py-section">
      <Container>
        <SectionIntro
          id="output-title"
          eyebrow={outputSection.eyebrow}
          title={outputSection.title}
          underlineLast={2}
        >
          {python ? "Explore the three files that reproduce a Python crash in the hotel booking app." : outputSection.intro}
        </SectionIntro>

        <div className="mt-6 flex justify-center">
          <ExamplePicker python={python} onChange={(next) => {
            setPython(next);
            select((next ? bookingPoints : galleryPoints)[0].file, 0);
          }} />
        </div>

        <div className="card-scale mt-6 grid gap-6 lg:mt-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,2.25fr)] lg:items-center lg:gap-14">
          <div>
            <ol className="grid grid-cols-2 gap-x-4 lg:block">
              {outputPoints.map((item, index) => {
                const active = index === point;
                return (
                  <li key={item.title}>
                    <button
                      type="button"
                      aria-pressed={active}
                      aria-controls="output-viewer"
                      onClick={() => select(item.file, index)}
                      className={cn(
                        "group relative flex h-full w-full gap-2 border-b py-3 text-left transition-colors lg:gap-4 lg:border-b-0 lg:border-l-2 lg:py-4 lg:pl-5",
                        active ? "border-accent text-ink" : "border-border text-muted hover:border-subtle hover:text-ink",
                      )}
                    >
                      <span className={cn("mt-0.5 font-mono text-code lg:mt-1", active && "text-accent-ink")}>
                        {String(index + 1).padStart(2, "0")}
                      </span>
                      <span>
                        <span className="block font-display text-[14px] font-medium leading-snug sm:text-[18px] lg:text-[length:calc(1.25*var(--card-unit))]">{item.title}</span>
                        <span className="mt-2 hidden text-body-sm text-muted lg:block">{item.body}</span>
                      </span>
                    </button>
                  </li>
                );
              })}
            </ol>
            <p className="mt-4 min-h-[4.5em] text-body-sm text-muted sm:min-h-[3em] lg:hidden">
              {point === null ? outputSection.browse : outputPoints[point].body}
            </p>
          </div>

          <div className="min-w-0">
            <button
              type="button"
              ref={treeToggle}
              aria-expanded={showFiles}
              aria-controls="output-tree"
              onClick={() => setShowFiles(!showFiles)}
              className="flex w-full items-center gap-2 py-3 text-label md:hidden"
            >
              <FolderOpenIcon size={18} aria-hidden className="text-accent-ink" />
              {root}/
              <span className="ml-auto text-muted">{showFiles ? outputSection.close : outputSection.files}</span>
              <AltArrowRightIcon size={14} aria-hidden className={showFiles ? "-rotate-90" : "rotate-90"} />
            </button>
            <div className="grid md:grid-cols-[calc(13.4375*var(--card-unit))_minmax(0,1fr)]">
              <nav
                id="output-tree"
                aria-label={outputSection.treeLabel}
                className={cn("h-[378px] py-1 pr-3 font-mono text-code md:block md:h-auto", !showFiles && "hidden")}
              >
                <TreeRow depth={0} icon={FolderOpenIcon} label={`${root}/`} />
                {!python && <TreeRow depth={1} icon={FolderOpenIcon} label={`${outputFolder.name}/`} />}
                {!python && <TreeRow depth={2} icon={FolderOpenIcon} label={outputSection.sourceFolder} />}
                {sources.map((item) => (
                  <FileRow key={item.path} depth={3} path={item.path} active={item.path === path} onSelect={openFile} />
                ))}
                {rootFiles.map((item) => (
                  <FileRow key={item.path} depth={python ? 1 : 2} path={item.path} active={item.path === path} onSelect={openFile} />
                ))}
                {!python && <TreeRow
                  depth={1}
                  icon={FolderIcon}
                  label={`${outputFolder.other.name}/`}
                  meta={fill(outputSection.otherFiles, { files: outputFolder.other.files })}
                />}
              </nav>

              <div
                id="output-viewer"
                className={cn("min-w-0 overflow-hidden rounded-lg bg-panel md:block dark:ring-1 dark:ring-border", showFiles && "hidden")}
              >
                <div className="flex h-12 items-center justify-between gap-2 border-b border-border px-4">
                  <p className="flex min-w-0 items-center gap-1.5 truncate font-mono text-code text-muted">
                    <span className="hidden sm:inline">{python ? root : outputFolder.name}</span>
                    <AltArrowRightIcon size={12} className="hidden flex-none sm:block" aria-hidden />
                    <span className="truncate text-ink">{file.path}</span>
                  </p>
                  <p className="flex-none font-mono text-code text-subtle">
                    {file.before ? (
                      <>
                        <span className="line-through">{file.before}</span>
                        <span className="mx-1">→</span>
                        <span className="text-accent-ink">{file.lines.length}</span> {units.line[file.lines.length === 1 ? 0 : 1]}
                      </>
                    ) : (
                      count(file.lines.length, units.line)
                    )}
                  </p>
                </div>

                <div
                  ref={viewer}
                  tabIndex={0}
                  role="region"
                  aria-label={file.path}
                  className="relative h-[330px] overflow-y-auto py-4 md:h-92.5 dark:bg-terminal"
                >
                  <FileLines file={file} highlight={highlight} />
                  {file.path.endsWith(".ts") && (
                    <div className="mx-4 mt-5 border-t border-dashed border-border pt-4 text-center md:mt-9">
                      <ImportMismatch />
                      <p className="mt-3 font-mono text-code text-danger">{outputSection.diagnostic}</p>
                      <button
                        type="button"
                        className="mt-2 inline-flex items-center gap-2 py-1 text-label hover:text-accent-ink"
                        onClick={() => file.path === "src/card.ts" ? select("src/dates.ts") : select("src/card.ts", 0)}
                      >
                        {file.path === "src/card.ts" ? outputSection.seeExport : outputSection.seeImport}
                        <AltArrowRightIcon size={14} aria-hidden />
                      </button>
                    </div>
                  )}
                </div>
              </div>
            </div>
            <div className="flex items-center justify-end gap-2 pt-4 text-[13px] text-muted">
              <LockIcon size={15} className="shrink-0" aria-hidden />
              <span><RichText text={python ? "Read-only preview of `bookings-repro`." : outputSection.note} /></span>
            </div>
          </div>
        </div>
      </Container>
    </section>
  );
}

function TreeRow({
  depth,
  icon: Icon,
  label,
  meta,
}: {
  depth: number;
  icon: typeof FolderIcon;
  label: string;
  meta?: string;
}) {
  return (
    <div
      className="flex h-[37px] items-center md:h-10 gap-2 text-ink"
      style={{ paddingLeft: `${0.25 + depth * 0.85}rem` }}
    >
      <Icon size={16} className="flex-none text-accent-ink" aria-hidden />
      <span className="truncate">{label}</span>
      {meta && <span className="ml-auto flex-none text-[11px] text-subtle">{meta}</span>}
    </div>
  );
}

function FileRow({
  depth,
  path,
  active,
  onSelect,
}: {
  depth: number;
  path: string;
  active: boolean;
  onSelect: (path: string) => void;
}) {
  const Icon = iconFor(path);
  return (
    <button
      type="button"
      aria-current={active ? "true" : undefined}
      onClick={() => onSelect(path)}
      className={cn(
        "flex h-[37px] w-full items-center md:h-10 gap-2 border-l-2 text-left transition-colors",
        active ? "border-accent bg-accent/10 text-ink" : "border-transparent text-muted hover:bg-panel/60 hover:text-ink",
      )}
      style={{ paddingLeft: `${0.25 + depth * 0.85}rem` }}
    >
      <Icon size={16} className={active ? "text-accent-ink" : "text-subtle"} aria-hidden />
      <span>{path.split("/").pop()}</span>
    </button>
  );
}

function FileLines({ file, highlight }: { file: OutputFile; highlight: number[] }) {
  return (
    <div className="font-mono text-[length:calc(0.78125*var(--card-unit))] leading-[1.8]">
      {file.lines.map((line, index) => {
        const marked = highlight.includes(index + 1);
        return (
          <div
            key={index}
            data-line={index + 1}
            className={cn(
              "grid grid-cols-[2.5rem_minmax(0,1fr)] border-l-2 pr-4 transition-colors duration-300",
              marked ? "border-accent bg-accent-soft" : "border-transparent",
            )}
          >
            <span className={cn("select-none pr-4 text-right", marked ? "text-accent-ink" : "text-subtle")}>
              {index + 1}
            </span>
            <code className="whitespace-pre-wrap [overflow-wrap:anywhere] text-ink">{line || " "}</code>
          </div>
        );
      })}
    </div>
  );
}
