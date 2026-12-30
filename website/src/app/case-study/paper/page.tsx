import { ArrowLeftIcon, DocumentTextIcon } from "@solar-icons/react/linear";
import type { Metadata } from "next";
import Link from "next/link";

import { PaperNavigation, PrintPaper } from "@/components/case-study/paper-navigation";
import { proseClasses } from "@/components/content/content-page";
import { JsonLd } from "@/components/seo/json-ld";
import { Container } from "@/components/ui/container";
import { UnderlinedTitle } from "@/components/ui/section-heading";
import Content from "@/content/paper.mdx";
import { paper } from "@/data/paper";
import { cn } from "@/lib/cn";
import { pageAt } from "@/lib/pages";
import { articleData, breadcrumbs, metadataOf } from "@/lib/seo";

export const metadata: Metadata = metadataOf(paper.href, "article");

export default function PaperPage() {
  return (
    <Container className="pt-6 pb-16 lg:pt-10 lg:pb-24">
      <JsonLd
        data={[
          articleData(pageAt(paper.href), paper.title),
          breadcrumbs({ name: "Case study", path: "/case-study" }, { name: paper.eyebrow, path: paper.href }),
        ]}
      />
      <div className="mb-9 flex items-center justify-between gap-3 border-b border-border-strong pb-3 lg:mb-12 print:hidden">
        <Link href="/case-study" className="inline-flex min-h-11 items-center gap-2 text-label text-ink-soft hover:text-accent-ink">
          <ArrowLeftIcon size={17} aria-hidden />
          {paper.back}
        </Link>
        <PrintPaper />
      </div>
      <div className="grid grid-cols-1 items-start gap-8 lg:grid-cols-[218px_minmax(0,1fr)] lg:gap-14 xl:gap-20 print:block">
        <PaperNavigation />
        <article id="technical-report" className="mx-auto w-full min-w-0 max-w-reading lg:mx-0 print:mx-auto">
          <header>
            <p className="flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-code text-muted">
              <span className="inline-flex items-center gap-2 text-accent-ink uppercase">
                <DocumentTextIcon size={18} aria-hidden />{paper.eyebrow}
              </span>
              <span aria-hidden>·</span>
              {paper.status}
            </p>
            <h1 className="mt-5 text-balance text-[clamp(28px,4vw,48px)] leading-[1.12] tracking-[-0.035em]">
              <UnderlinedTitle title={paper.title} words={2} />
            </h1>
            <p className="mt-6 text-pretty text-muted sm:text-body-lg">{paper.intro}</p>
            <p className="mt-6 flex flex-wrap items-center gap-x-4 gap-y-1 text-body-sm text-muted">
              <span className="font-semibold text-ink">{paper.byline}</span>
              <span>{paper.date} · {paper.version}</span>
            </p>
          </header>

          <section aria-labelledby="abstract" className="mt-10 border-l-[3px] border-accent pl-5 sm:pl-7">
            <h2 id="abstract" className="text-[21px]">{paper.abstractTitle}</h2>
            <p className="mt-3 text-pretty leading-[1.8] text-ink-soft">{paper.abstract}</p>
          </section>

          <div className={cn(
            proseClasses,
            "mt-12 leading-[1.8] [overflow-wrap:anywhere] sm:text-[17px] [&_em]:pr-[0.12em]",
            "[&_h2]:border-t [&_h2]:border-border-strong [&_h2]:pt-7 [&_h2]:tracking-tight [&_h3]:mt-9 [&_h3]:text-[19px]",
            "[&_table]:min-w-[28rem] [&_table]:[overflow-wrap:normal] [&_th]:py-2.5 [&_td:first-child]:font-medium",
            "[&_table:has(th:nth-child(5))]:min-w-[39rem] [&_li[id]]:text-body-sm [&_li:target]:bg-accent-soft",
            "[&_code]:whitespace-pre-wrap print:[&_table]:min-w-0! print:[&_td]:px-1.5 print:[&_th]:px-1.5",
          )}>
            <Content />
          </div>
        </article>
      </div>
    </Container>
  );
}
