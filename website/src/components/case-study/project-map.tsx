"use client";

import { motion } from "framer-motion";

import { projectFolders, projectMap } from "@/data/case-study";
import { cn } from "@/lib/cn";
import { ease } from "@/lib/motion";
import { type Box, treemap } from "@/lib/treemap";

const shapes = [
  { width: 1096, height: 330, className: "hidden sm:block" },
  { width: 330, height: 330, className: "sm:hidden" },
];

const rect = ({ x, y, width, height }: Box) =>
  `M${x.toFixed(1)} ${y.toFixed(1)}h${width.toFixed(1)}v${height.toFixed(1)}h${(-width).toFixed(1)}Z`;

function inset({ x, y, width, height }: Box, by: number): Box {
  return { x: x + by, y: y + by, width: Math.max(0.5, width - 2 * by), height: Math.max(0.5, height - 2 * by) };
}

/** One outline for the removed files, and a tile for each file that was kept. */
function draw(width: number, height: number) {
  const removed: string[] = [];
  const kept: { tile: Box; code: Box }[] = [];
  const folders = treemap(
    projectFolders.map((folder) => folder.reduce((sum, file) => sum + file.lines, 0)),
    { x: 0, y: 0, width, height },
  );
  projectFolders.forEach((folder, index) => {
    const tiles = treemap(folder.map((file) => file.lines), inset(folders[index], 1.5));
    folder.forEach((file, i) => {
      const tile = inset(tiles[i], 0.6);
      if (!file.kept) {
        removed.push(rect(tile));
        return;
      }
      const left = tile.height * (file.kept / file.lines);
      kept.push({ tile, code: { ...tile, y: tile.y + tile.height - left, height: left } });
    });
  });
  return { removed: removed.join(""), kept };
}

const maps = shapes.map((shape) => ({ ...shape, ...draw(shape.width, shape.height) }));

/** On a phone the files and the lines each get their own row. */
function Total({ files, lines }: { files: string; lines: string }) {
  return (
    <>
      <span className="block sm:inline">
        {files}
        <span className="max-sm:sr-only">, </span>
      </span>
      <span className="block sm:inline">{lines}</span>
    </>
  );
}

/** Every file of the website copy, to scale. The removed ones fade once seen. */
export function ProjectMap() {
  return (
    <figure className="overflow-hidden rounded-xl border border-border bg-panel">
      <div className="grid grid-cols-2 gap-4 px-4 py-4 sm:px-6 sm:py-5">
        <p>
          <span className="block text-body-sm text-muted">{projectMap.beforeNote}</span>
          <span className="font-display text-[18px] leading-snug font-semibold tracking-tight sm:text-[24px]"><Total {...projectMap.before} /></span>
        </p>
        <p className="text-right">
          <span className="block text-body-sm text-muted">{projectMap.afterNote}</span>
          <span className="font-display text-[18px] leading-snug font-semibold tracking-tight text-accent-ink sm:text-[24px]"><Total {...projectMap.after} /></span>
        </p>
      </div>
      <div className="px-3 sm:px-6">
        {maps.map(({ width, height, className, removed, kept }) => (
          <svg
            key={width}
            role="img"
            aria-label={projectMap.label}
            viewBox={`0 0 ${width} ${height}`}
            className={cn("w-full overflow-visible", className)}
          >
            <path d={removed} className="fill-surface stroke-border-strong" strokeWidth="0.8" />
            <motion.path
              d={removed}
              className="fill-border-strong"
              initial={{ opacity: 1 }}
              whileInView={{ opacity: 0 }}
              viewport={{ once: true, amount: 0.6 }}
              transition={{ ease, duration: 1.4, delay: 0.5 }}
            />
            {kept.map(({ tile, code }) => (
              <g key={tile.x}>
                <path d={rect(tile)} className="fill-accent-soft stroke-accent" strokeWidth="1.6" />
                <path d={rect(code)} className="fill-accent" />
              </g>
            ))}
          </svg>
        ))}
      </div>
      <figcaption className="px-4 py-4 text-body-sm text-muted sm:px-6">{projectMap.caption}</figcaption>
    </figure>
  );
}
