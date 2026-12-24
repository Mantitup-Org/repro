"use client";

import { CheckIcon, CopyIcon } from "@solar-icons/react/linear";
import { useRef } from "react";

import { copyLabels } from "@/data/ui";
import { cn } from "@/lib/cn";
import { useClipboard } from "./copy-button";

/** One command people can copy, shown with a prompt. */
export function Command({ command, className }: { command: string; className?: string }) {
  const code = useRef<HTMLElement>(null);
  const { status, copy } = useClipboard(command);
  const copied = status === "copied";
  const [program, ...args] = command.split(" ");

  async function copyCommand() {
    const success = await copy();
    if (!success && code.current) window.getSelection()?.selectAllChildren(code.current);
  }

  return (
    <div className={cn("relative max-w-full", className)}>
      <button
        type="button"
        onClick={copyCommand}
        aria-label={`Copy command ${command}`}
        className="group flex h-12 max-w-full items-center gap-2 rounded-xl border border-terminal-line bg-terminal px-3 text-terminal-text transition-colors hover:border-accent focus-visible:border-accent sm:gap-3 sm:px-4 dark:border-border-strong dark:hover:border-accent"
      >
        <svg
          aria-hidden
          viewBox="0 0 22 18"
          fill="none"
          stroke="currentColor"
          strokeWidth="2.2"
          strokeLinecap="round"
          strokeLinejoin="round"
          className="w-[18px] shrink-0 text-accent sm:w-5"
        >
          <path d="m2 3 6 6-6 6m9 0h9" />
        </svg>
        <code ref={code} className="min-w-0 select-text overflow-x-auto whitespace-pre font-mono text-[13px] sm:text-[15px]">
          <span className="text-white">{program}</span>{args.length > 0 && ` ${args.join(" ")}`}
        </code>
        <span
          aria-hidden
          className={cn(
            "ml-1 flex h-5 shrink-0 items-center border-l border-white/20 pl-3 transition-colors sm:ml-2 sm:pl-4",
            copied ? "text-terminal-ok" : "text-terminal-text group-hover:text-accent group-focus-visible:text-accent",
          )}
        >
          {copied ? <CheckIcon size={17} /> : <CopyIcon size={17} />}
        </span>
      </button>
      <span
        role="status"
        className={status === "failed" ? "absolute inset-x-0 bottom-full mb-2 text-body-sm text-muted" : "sr-only"}
      >
        {copied ? copyLabels.copied : status === "failed" ? "Copy the selected text manually." : ""}
      </span>
    </div>
  );
}
