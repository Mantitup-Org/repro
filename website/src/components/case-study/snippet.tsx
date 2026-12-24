import { cn } from "@/lib/cn";
import type { CodeSnippet, SnippetLine } from "@/types/case-study";

const signs: Partial<Record<NonNullable<SnippetLine["tone"]>, string>> = { command: "$ ", add: "+ ", remove: "- " };

const tones = {
  terminal: { command: "text-white", error: "text-terminal-error", ok: "text-terminal-ok", mark: "", add: "", remove: "" },
  code: {
    command: "",
    error: "",
    ok: "",
    mark: "bg-accent-soft",
    add: "bg-accent-soft",
    remove: "text-muted line-through decoration-1",
  },
};

/** A few lines of code or terminal output, with some of them marked. */
export function Snippet({ title, terminal = false, lines }: CodeSnippet) {
  const palette = tones[terminal ? "terminal" : "code"];
  return (
    <figure
      className={cn(
        "min-w-0 overflow-hidden rounded-lg border",
        terminal ? "border-terminal-line bg-terminal text-terminal-text" : "border-border bg-panel text-ink",
      )}
    >
      <figcaption
        className={cn(
          "border-b px-4 py-2 font-mono text-code",
          terminal ? "border-terminal-line text-terminal-muted" : "border-border text-muted",
        )}
      >
        {title}
      </figcaption>
      <pre tabIndex={0} className="overflow-x-auto py-3 font-mono text-[13px] leading-[1.7] focus-visible:-outline-offset-2">
        <code className="block w-max min-w-full">
          {lines.map(({ text, tone }, index) => (
            <span key={index} className={cn("block min-h-[1.7em] px-4", tone && palette[tone])}>
              {tone && signs[tone] && (
                <span className={cn("inline-block select-none", terminal ? "text-accent" : "no-underline")}>{signs[tone]}</span>
              )}
              {text}
            </span>
          ))}
        </code>
      </pre>
    </figure>
  );
}
