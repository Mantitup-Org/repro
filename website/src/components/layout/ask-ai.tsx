"use client";

import { AiLogo } from "@/components/ui/ai-logo";
import { askAi } from "@/data/layout";
import { fill } from "@/lib/format";

/** Links that open an AI assistant with a question about Repro. */
export function AskAi() {
  return (
    <div className="mt-10">
      <h2 id="ask-ai" className="font-mono text-code font-normal uppercase text-subtle">{askAi.title}</h2>
      <ul aria-labelledby="ask-ai" className="mt-4 flex flex-wrap gap-2">
        {askAi.assistants.map(({ name, logo, chat }) => {
          const label = fill(askAi.label, { name });
          return (
            <li key={name}>
              <a
                href={chat + encodeURIComponent(askAi.question)}
                target="_blank"
                rel="noreferrer"
                aria-label={label}
                title={label}
                // The link works without the copy, so a browser that refuses it changes nothing.
                onClick={() => void navigator.clipboard?.writeText(askAi.question).catch(() => {})}
                className="grid size-10 place-items-center rounded-full border border-border bg-panel text-muted transition-colors hover:border-ink hover:text-ink focus-visible:border-ink focus-visible:text-ink"
              >
                <AiLogo name={logo} />
              </a>
            </li>
          );
        })}
      </ul>
      <p className="mt-3 max-w-sm text-body-sm text-muted">{askAi.note}</p>
    </div>
  );
}
