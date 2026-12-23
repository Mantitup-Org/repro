import { ArrowRightIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { HistoryArt, IssueArt, RollbackArt, ServerArt } from "@/components/illustrations/tools";
import { Reveal, RevealGroup, RevealItem } from "@/components/motion/reveal";
import { Container } from "@/components/ui/container";
import { CopyButton } from "@/components/ui/copy-button";
import { SectionIntro } from "@/components/ui/section-heading";
import { tools, toolsSection } from "@/data/tools";

const illustrations = {
  bisect: HistoryArt,
  dependencies: RollbackArt,
  issue: IssueArt,
  mcp: ServerArt,
};

export function Tools() {
  return (
    <section id="tools" aria-labelledby="tools-title" className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro id="tools-title" eyebrow={toolsSection.eyebrow} title={toolsSection.title}>
            {toolsSection.intro}
          </SectionIntro>
        </Reveal>

        <RevealGroup className="mt-14 grid gap-5 md:grid-cols-2 lg:gap-6">
          {tools.map((tool) => {
            const Art = illustrations[tool.id];
            return (
              <RevealItem key={tool.id} className="min-w-0">
                <article
                  id={`feature-${tool.id}`}
                  aria-labelledby={`tool-${tool.id}`}
                  className="flex h-full scroll-mt-6 flex-col overflow-hidden rounded-xl border border-border bg-panel transition-colors hover:border-border-strong focus-within:border-accent"
                >
                  <Link
                    href={tool.href}
                    aria-label={`${tool.title} documentation`}
                    className="group block focus-visible:-outline-offset-2"
                  >
                    <div className="relative flex h-36 items-center justify-center px-5 sm:h-40">
                      <div
                        aria-hidden
                        className="absolute inset-0 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:14px_14px] opacity-60 [mask-image:linear-gradient(black_40%,transparent)]"
                      />
                      <Art />
                    </div>
                    <h3
                      id={`tool-${tool.id}`}
                      className="flex items-center justify-between gap-3 px-5 text-[21px] leading-tight font-medium tracking-tight sm:px-7 lg:text-headline-mobile"
                    >
                      {tool.title}
                      <ArrowRightIcon
                        size={22}
                        aria-hidden
                        className="flex-none text-muted transition duration-200 group-hover:text-accent-ink motion-safe:group-hover:translate-x-1"
                      />
                    </h3>
                  </Link>
                  <p className="mt-2 flex-1 px-5 pb-6 text-pretty text-muted sm:px-7">
                    {tool.description}
                  </p>
                  <div className="flex items-center gap-2 border-t border-border bg-surface py-3 pr-3 pl-5 sm:pr-5 sm:pl-7">
                    <span className="font-mono text-[13px] leading-5 text-accent-ink" aria-hidden>$</span>
                    <code className="min-w-0 flex-1 font-mono text-[12px] leading-5 text-balance break-words text-ink-soft">
                      {tool.command}
                    </code>
                    <CopyButton text={tool.command} />
                  </div>
                </article>
              </RevealItem>
            );
          })}
        </RevealGroup>
      </Container>
    </section>
  );
}
