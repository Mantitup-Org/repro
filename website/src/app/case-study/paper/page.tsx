import { AltArrowDownIcon, ArrowLeftIcon } from "@solar-icons/react/linear";
import type { Metadata } from "next";
import Link from "next/link";

import { proseClasses } from "@/components/content/content-page";
import { Container } from "@/components/ui/container";
import Content from "@/content/paper.mdx";
import { paper } from "@/data/paper";
import { cn } from "@/lib/cn";

export const metadata: Metadata = {
  ...paper.meta,
  alternates: { canonical: paper.href },
};

function Contents() {
  return (
    <ol className="space-y-0.5">
      {paper.sections.map((section, index) => (
        <li key={section.id}>
          <a href={`#${section.id}`} className="flex gap-2.5 rounded-md px-2 py-1.5 text-body-sm text-muted transition-colors hover:text-ink">
            {/* The reference list has no number, as in the text. */}
            <span aria-hidden className="w-3 tabular-nums">{index < paper.sections.length - 1 && index + 1}</span>
            {section.title}
          </a>
        </li>
      ))}
    </ol>
  );
}

export default function PaperPage() {
  return (
    <Container className="py-8 lg:grid lg:grid-cols-[200px_minmax(0,1fr)] lg:gap-10 lg:py-12">
      <aside>
        <div className="lg:sticky lg:top-[calc(var(--header-height)+1.5rem)]">
          <Link href="/case-study" className="inline-flex min-h-11 items-center gap-1.5 px-2 text-label text-ink hover:text-accent-ink">
            <ArrowLeftIcon size={16} aria-hidden />
            {paper.back}
          </Link>
          <nav aria-label={paper.contents} className="mt-4 hidden lg:block">
            <p className="mb-2 px-2 text-label text-ink">{paper.contents}</p>
            <Contents />
          </nav>
        </div>
      </aside>

      <article className="mt-3 min-w-0 rounded-xl border border-border bg-panel px-5 py-10 sm:px-10 sm:py-14 lg:mt-0">
        <div className="mx-auto max-w-reading">
          <header className="text-center">
            <p className="text-body-sm text-muted">
              {paper.eyebrow} · {paper.status}
            </p>
            <h1 className="mt-4 text-balance text-[clamp(28px,4.6vw,42px)] leading-[1.15] tracking-[-0.025em]">{paper.title}</h1>
            <p className="mx-auto mt-4 max-w-xl text-balance text-muted sm:text-body-lg">{paper.intro}</p>
            <p className="mt-6 text-body-sm text-ink-soft">
              {paper.byline}
              <span className="block text-muted">
                {paper.date} · {paper.version}
              </span>
            </p>
          </header>

          <section aria-labelledby="abstract" className="mt-10 border-y border-border py-7 sm:px-8">
            <h2 id="abstract" className="text-center text-label-lg">{paper.abstractTitle}</h2>
            <p className="mt-3 text-pretty text-[15px] leading-relaxed text-ink-soft">{paper.abstract}</p>
          </section>

          <details className="group mt-6 rounded-lg border border-border lg:hidden">
            <summary className="flex min-h-11 cursor-pointer list-none items-center justify-between px-4 text-label [&::-webkit-details-marker]:hidden">
              {paper.contents}
              <AltArrowDownIcon size={16} aria-hidden className="group-open:rotate-180" />
            </summary>
            <div className="border-t border-border p-2">
              <Contents />
            </div>
          </details>

          <div className={cn(proseClasses, "mt-10 max-w-none [&_em]:pr-[0.12em] [&_h3]:mt-8 [&_th]:py-2.5 [&_li[id]]:scroll-mt-24 [&_li[id]]:text-body-sm [&_li:target]:bg-accent-soft")}>
            <Content />
          </div>
        </div>
      </article>
    </Container>
  );
}
