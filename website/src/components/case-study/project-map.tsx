"use client";

import { ArrowRightIcon, CodeFileIcon } from "@solar-icons/react/linear";
import { motion, useReducedMotion } from "framer-motion";
import { useState } from "react";

import { FilesArt, LinesArt } from "@/components/illustrations/results";
import { projectFolders, projectMap } from "@/data/case-study";
import { cn } from "@/lib/cn";
import { type Box, treemap } from "@/lib/treemap";

const shapes = [
  { width: 1096, height: 296, className: "hidden sm:block" },
  { width: 340, height: 284, className: "sm:hidden" },
];

const rect = ({ x, y, width, height }: Box) =>
  `M${x.toFixed(1)} ${y.toFixed(1)}h${width.toFixed(1)}v${height.toFixed(1)}h${(-width).toFixed(1)}Z`;

function inset({ x, y, width, height }: Box, by: number): Box {
  return { x: x + by, y: y + by, width: Math.max(0.5, width - 2 * by), height: Math.max(0.5, height - 2 * by) };
}

/** One outline for the removed files, and a tile for each file that was kept. */
function draw(width: number, height: number) {
  const removed: string[] = [];
  const kept: { tile: Box; code: Box; label: string }[] = [];
  const folders = treemap(
    projectFolders.map((folder) => folder.reduce((sum, file) => sum + file.lines, 0)),
    { x: 0, y: 0, width, height },
  );
  projectFolders.forEach((folder, index) => {
    const tiles = treemap(folder.map((file) => file.lines), inset(folders[index], 2));
    folder.forEach((file, i) => {
      const tile = inset(tiles[i], 1.2);
      if (!file.kept) {
        removed.push(rect(tile));
        return;
      }
      const left = tile.height * (file.kept / file.lines);
      kept.push({
        tile,
        code: { ...tile, y: tile.y + tile.height - left, height: left },
        label: `${file.path} · ${file.kept} of ${file.lines} lines kept`,
      });
    });
  });
  return { removed: removed.join(""), kept };
}

const maps = shapes.map((shape) => ({ ...shape, ...draw(shape.width, shape.height) }));
const keptFiles = projectFolders.flat().filter((file) => file.kept !== undefined);

function Total({ after = false }: { after?: boolean }) {
  const { files, lines } = after ? projectMap.after : projectMap.before;
  const Art = after ? LinesArt : FilesArt;
  return (
    <div className={cn("flex items-center gap-4", after && "flex-row-reverse text-right")}>
      <div className="hidden md:block"><Art /></div>
      <div>
        <p className="text-body-sm text-muted max-sm:text-[12px]">{after ? projectMap.afterNote : projectMap.beforeNote}</p>
        <p className="mt-1 font-display text-[clamp(18px,2.25vw,26px)] leading-tight font-semibold tracking-tight">
          <span className={after ? "text-accent-ink" : undefined}>{lines}</span>
          <span className="mx-2 hidden text-subtle sm:inline" aria-hidden>&middot;</span>
          <span className="block text-body-sm text-ink-soft sm:inline sm:text-label-lg">{files}</span>
        </p>
      </div>
    </div>
  );
}

export function ProjectMap() {
  const [details, setDetails] = useState(false);
  const reducedMotion = useReducedMotion();
  return (
    <figure>
      <div className="grid grid-cols-[1fr_auto_1fr] items-center gap-2">
        <Total />
        <svg viewBox="0 0 140 30" aria-hidden className="w-[12vw] max-w-36 fill-none stroke-muted max-sm:hidden" strokeWidth="2" strokeLinecap="round">
          <path d="M3 24Q69-11 135 21" strokeDasharray="3 7" />
          <path d="m124 6 12 16-21 4" />
        </svg>
        <ArrowRightIcon size={18} aria-hidden className="shrink-0 text-muted sm:hidden" />
        <Total after />
      </div>

      {/* Keep the map and file list in the same space when switching views. */}
      <div id="crash-files" className="mt-5 grid overflow-hidden rounded-lg border border-border/60 bg-panel p-0.5 sm:p-1">
        {maps.map(({ width, height, className, removed, kept }) => (
          <svg
            key={width}
            role="img"
            aria-label={projectMap.label}
            viewBox={`0 0 ${width} ${height}`}
            preserveAspectRatio="none"
            className={cn("col-start-1 row-start-1 h-full min-h-52 w-full", className, details && "invisible")}
          >
            <path d={removed} className="fill-surface-strong stroke-border-strong" strokeWidth="0.9" />
            <motion.path
              d={removed}
              className="fill-border-strong motion-reduce:hidden"
              initial={{ opacity: 0.85 }}
              whileInView={{ opacity: 0 }}
              viewport={{ once: true, amount: 0.45 }}
              transition={{ duration: reducedMotion ? 0 : 1.2 }}
            />
            {kept.map(({ tile, code, label }) => (
              <g key={label}>
                <title>{label}</title>
                <path d={rect(tile)} className="fill-accent-soft stroke-accent" strokeWidth="2" strokeLinejoin="round" />
                <path d={rect(code)} className="fill-accent" />
              </g>
            ))}
          </svg>
        ))}
        <ul className={cn("col-start-1 row-start-1 mx-auto grid w-full max-w-4xl content-center divide-y divide-border px-3 sm:px-6", !details && "invisible")}>
          {keptFiles.map((file) => (
            <li key={file.path} className="grid gap-1 py-3 text-body-sm sm:grid-cols-[1fr_auto] sm:items-center sm:gap-5 sm:py-5 md:grid-cols-[16rem_1fr_8rem] lg:gap-10">
              <span className="flex items-center gap-2">
                <CodeFileIcon size={20} aria-hidden className="hidden text-accent-ink sm:block" />
                <code className="text-[13px] sm:text-label">{file.path}</code>
              </span>
              <span aria-hidden className="hidden h-2 overflow-hidden rounded-full bg-surface-strong md:block">
                <span className="block h-full rounded-full bg-accent" style={{ width: `${100 * file.kept / file.lines}%` }} />
              </span>
              <span className="flex items-center gap-2 text-muted tabular-nums sm:justify-end">
                {file.lines} <ArrowRightIcon size={15} aria-label="to" />
                <strong className="text-accent-ink">{file.kept} lines</strong>
              </span>
            </li>
          ))}
        </ul>
      </div>
      <figcaption className="mt-2 flex flex-col items-center justify-between gap-x-5 text-center text-body-sm text-muted sm:flex-row sm:text-left">
        <span className="grid max-sm:pt-2">
          <span className={cn("col-start-1 row-start-1", details && "invisible")}>{projectMap.caption}</span>
          <span className={cn("col-start-1 row-start-1", !details && "invisible")}>{projectMap.keptCaption}</span>
        </span>
        <button
          type="button"
          aria-controls="crash-files"
          onClick={() => setDetails(!details)}
          className="group inline-flex min-h-11 shrink-0 items-center gap-2 text-label text-ink hover:text-accent-ink"
        >
          {details ? "Back to file map" : "Inspect the 3 files"}
          <ArrowRightIcon
            size={17}
            aria-hidden
            className={cn("motion-safe:transition-transform", details ? "order-first rotate-180 motion-safe:group-hover:-translate-x-1" : "motion-safe:group-hover:translate-x-1")}
          />
        </button>
      </figcaption>
    </figure>
  );
}
