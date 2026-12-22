import { cn } from "@/lib/cn";
import { CopyButton } from "./copy-button";

/** One command people can copy, shown with a prompt. */
export function Command({ command, className }: { command: string; className?: string }) {
  return (
    <div
      className={cn(
        "inline-flex h-12 max-w-full items-center gap-3 rounded-md border border-border bg-panel pl-5 pr-2 font-mono text-[15px]",
        className,
      )}
    >
      <span aria-hidden className="select-none text-accent-ink">
        $
      </span>
      <code className="min-w-0 overflow-x-auto whitespace-nowrap pr-2 text-ink">{command}</code>
      <CopyButton text={command} />
    </div>
  );
}
