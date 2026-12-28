import Image from "next/image";
import type { ReactElement } from "react";
import { cn } from "@/lib/cn";
import { codeFallbackLabel, codeLabels } from "@/data/ui";
import { CopyButton } from "./copy-button";

/** A block of code with its language and a copy button. */
export function CodeBlock({
  code,
  language,
  title,
  switcher,
  className,
}: {
  code: string;
  language?: string;
  /** Replaces the language label, for example with a file name. */
  title?: string;
  switcher?: ReactElement;
  className?: string;
}) {
  const label = title ?? (language ? (codeLabels[language] ?? language) : codeFallbackLabel);
  return (
    <div className={cn("not-prose my-6 overflow-hidden rounded-lg border border-border bg-panel", className)}>
      <div className={cn(
        "flex items-center gap-2 border-b border-border pr-1",
        switcher ? "h-11 pl-1.5" : "h-9 pl-4",
      )}>
        {switcher}
        <span className={cn(
          "items-center gap-2 font-mono text-code uppercase text-muted",
          switcher ? "ml-auto hidden sm:flex" : "flex",
        )}>
          {!switcher && (language === "python" || language === "py") && <Image src="/languages/python.svg" width={16} height={16} alt="" unoptimized />}
          {label}
        </span>
        <CopyButton key={code} text={code} className={switcher ? "ml-auto sm:ml-0" : "ml-auto"} />
      </div>
      <pre
        className={cn(
          "overflow-x-auto p-4 font-mono text-[13px] leading-[1.6] text-ink dark:bg-terminal dark:text-terminal-text",
          switcher && language === "sh" && "max-sm:whitespace-pre-wrap max-sm:[overflow-wrap:anywhere]",
          // A prompt is prose to paste, so it wraps instead of scrolling.
          language === "prompt" && "whitespace-pre-wrap break-words",
        )}
      >
        <code>{code}</code>
      </pre>
    </div>
  );
}
