import Image from "next/image";
import { cn } from "@/lib/cn";
import { codeFallbackLabel, codeLabels } from "@/data/ui";
import { CopyButton } from "./copy-button";

/** A block of code with its language and a copy button. */
export function CodeBlock({
  code,
  language,
  title,
  className,
}: {
  code: string;
  language?: string;
  /** Replaces the language label, for example with a file name. */
  title?: string;
  className?: string;
}) {
  const label = title ?? (language ? (codeLabels[language] ?? language) : codeFallbackLabel);
  return (
    <div className={cn("not-prose my-6 overflow-hidden rounded-lg border border-border bg-panel", className)}>
      <div className="flex h-9 items-center justify-between border-b border-border pl-4 pr-1">
        <span className="flex items-center gap-2 font-mono text-code uppercase text-muted">
          {(language === "python" || language === "py") && <Image src="/languages/python.svg" width={16} height={16} alt="" unoptimized />}
          {label}
        </span>
        <CopyButton text={code} />
      </div>
      <pre
        className={cn(
          "overflow-x-auto p-4 font-mono text-[13px] leading-[1.6] text-ink dark:bg-terminal dark:text-terminal-text",
          // A prompt is prose to paste, so it wraps instead of scrolling.
          language === "prompt" && "whitespace-pre-wrap break-words",
        )}
      >
        <code>{code}</code>
      </pre>
    </div>
  );
}
