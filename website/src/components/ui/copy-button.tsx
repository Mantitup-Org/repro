"use client";

import { CheckIcon, CopyIcon } from "@solar-icons/react/linear";
import { useEffect, useRef, useState } from "react";

import { cn } from "@/lib/cn";
import { copyLabels } from "@/data/ui";

const tones = {
  light: "text-muted hover:bg-surface-strong hover:text-ink",
  dark: "text-terminal-muted hover:bg-terminal-line hover:text-white",
};

export function useClipboard(text: string) {
  const [status, setStatus] = useState<"idle" | "copied" | "failed">("idle");
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  useEffect(() => () => clearTimeout(timer.current), []);

  async function copy() {
    let success = false;
    try {
      await navigator.clipboard.writeText(text);
      success = true;
    } catch {
      // A blocked clipboard still allows manual copying.
    }
    clearTimeout(timer.current);
    setStatus(success ? "copied" : "failed");
    timer.current = setTimeout(() => setStatus("idle"), success ? 1600 : 3500);
    return success;
  }

  return { status, copy };
}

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
  const { status, copy } = useClipboard(text);
  const copied = status === "copied";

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
