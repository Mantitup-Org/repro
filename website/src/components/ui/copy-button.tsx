"use client";

import { CheckIcon, CopyIcon } from "@solar-icons/react/linear";
import { useEffect, useState } from "react";

import { cn } from "@/lib/cn";
import { copyLabels } from "@/data/ui";

const tones = {
  light: "text-muted hover:bg-surface-strong hover:text-ink",
  dark: "text-terminal-muted hover:bg-terminal-line hover:text-white",
};

/** Copies `text` to the clipboard and confirms it for a moment. */
export function CopyButton({
  text,
  tone = "light",
  className,
}: {
  text: string;
  tone?: keyof typeof tones;
  className?: string;
}) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(timer);
  }, [copied]);

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
    } catch {
      // The clipboard can be blocked. Selecting the text still works.
    }
  }

  return (
    <button
      type="button"
      onClick={copy}
      aria-label={copied ? copyLabels.copied : copyLabels.copy}
      className={cn(
        "inline-flex size-7 flex-none items-center justify-center rounded-md transition-colors",
        tones[tone],
        className,
      )}
    >
      {copied ? <CheckIcon size={15} aria-hidden /> : <CopyIcon size={15} aria-hidden />}
    </button>
  );
}
