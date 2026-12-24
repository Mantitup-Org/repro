"use client";

import { AltArrowDownIcon, PrinterIcon } from "@solar-icons/react/linear";
import { useEffect, useRef, useState } from "react";

import { paper } from "@/data/paper";

const sections = [{ id: "abstract", title: paper.abstractTitle }, ...paper.sections];

export function PrintPaper() {
  return (
    <button
      type="button"
      onClick={() => window.print()}
      className="inline-flex min-h-11 items-center gap-2 text-label text-ink-soft hover:text-accent-ink"
    >
      <PrinterIcon size={18} aria-hidden />
      Print
    </button>
  );
}

export function PaperNavigation() {
  const [active, setActive] = useState("abstract");
  const menu = useRef<HTMLDetailsElement>(null);

  useEffect(() => {
    const headings = sections.map(({ id }) => document.getElementById(id));
    let frame = 0;
    function update() {
      frame = 0;
      let current = "abstract";
      for (const heading of headings) {
        if (heading && heading.getBoundingClientRect().top <= 140) current = heading.id;
      }
      setActive(current);
    }
    function schedule() {
      if (!frame) frame = requestAnimationFrame(update);
    }
    update();
    window.addEventListener("scroll", schedule, { passive: true });
    window.addEventListener("resize", schedule);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("scroll", schedule);
      window.removeEventListener("resize", schedule);
    };
  }, []);

  const links = (
    <ol>
      {sections.map(({ id, title }, index) => (
        <li key={id}>
          <a
            href={`#${id}`}
            aria-current={active === id ? "location" : undefined}
            onClick={() => {
              if (menu.current) menu.current.open = false;
            }}
            className="group flex min-h-11 items-center gap-3 border-l-2 border-transparent px-4 text-body-sm text-muted transition-colors hover:text-ink aria-[current=location]:border-accent aria-[current=location]:bg-accent-soft aria-[current=location]:text-ink lg:min-h-10"
          >
            <span aria-hidden className="w-5 font-mono text-code group-aria-[current=location]:text-accent-ink">
              {index === 0 || id === "references" ? "—" : String(index).padStart(2, "0")}
            </span>
            {title}
          </a>
        </li>
      ))}
    </ol>
  );

  return (
    <nav aria-label={paper.contents} className="lg:sticky lg:top-[calc(var(--header-height)+1.5rem)] lg:max-h-[calc(100dvh-var(--header-height)-3rem)] lg:overflow-y-auto print:hidden">
      <div className="hidden lg:block">
        <p className="mb-4 pl-4 font-mono text-code uppercase text-muted">{paper.contents}</p>
        {links}
      </div>
      <details ref={menu} className="group rounded-lg border border-border bg-panel lg:hidden">
        <summary className="flex min-h-12 cursor-pointer list-none items-center justify-between px-4 text-label [&::-webkit-details-marker]:hidden">
          {paper.contents}
          <AltArrowDownIcon size={17} aria-hidden className="group-open:rotate-180" />
        </summary>
        {links}
      </details>
    </nav>
  );
}
