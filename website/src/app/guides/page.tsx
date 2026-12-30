import {
  ArrowRightIcon,
  BugIcon,
  CodeFileIcon,
  LayersIcon,
  TestTubeIcon,
} from "@solar-icons/react/linear";
import type { Metadata } from "next";
import Link from "next/link";

import { GuideSketches } from "@/components/illustrations/background";
import { Capture, Export, Reduce } from "@/components/illustrations/process";
import { FilesArt } from "@/components/illustrations/results";
import { Container } from "@/components/ui/container";
import { Eyebrow, UnderlinedTitle } from "@/components/ui/section-heading";
import { guidesPage } from "@/data/pages";
import { cn } from "@/lib/cn";
import { canonicalFor } from "@/lib/content";
import { guidesCollection } from "@/lib/collections";
import { metadataOf } from "@/lib/seo";
import type { ContentItem } from "@/types/content";

export const metadata: Metadata = metadataOf("/guides");

const starterArt: Record<string, typeof Reduce> = {
  "first-reduction": Reduce,
  "share-a-reproduction": Export,
  "minimal-reproducible-example": Capture,
  "test-case-reduction-tools": FilesArt,
};

const bugIcons: Record<string, typeof BugIcon> = {
  TypeScript: CodeFileIcon,
  Runtime: BugIcon,
  Tests: TestTubeIcon,
  Build: LayersIcon,
};

function GuideArrow({ className }: { className?: string }) {
  return (
    <ArrowRightIcon
      size={20}
      aria-hidden
      className={cn(
        "shrink-0 text-muted transition group-hover:text-accent-ink group-focus-visible:text-accent-ink motion-safe:group-hover:translate-x-1",
        className,
      )}
    />
  );
}

function StarterGuide({ item }: { item: ContentItem }) {
  const Art = starterArt[item.slug];
  return (
    <Link
      href={canonicalFor(guidesCollection, item)}
      className="group relative grid h-full grid-cols-[1fr_auto] items-center gap-x-3 overflow-hidden rounded-xl border border-border bg-panel p-5 transition-colors hover:border-accent focus-visible:border-accent sm:p-6 lg:grid-rows-[auto_1fr] lg:gap-x-5 lg:p-7"
    >
      <div>
        <span className="font-mono text-code uppercase text-accent-ink">{item.tag}</span>
        <h3 className="mt-2 text-balance text-[19px] leading-tight lg:text-[length:calc(1.375*var(--card-unit))]">
          {item.title}
          {/* Keeps the arrow beside the last word when the title wraps. */}
          <span className="whitespace-nowrap">
            &nbsp;
            <GuideArrow className="inline-block align-[-0.2em]" />
          </span>
        </h3>
      </div>
      <p className="col-span-2 mt-3 self-start text-pretty text-body-sm text-muted sm:text-body md:text-body-sm lg:col-span-1 lg:text-body">
        {item.description}
      </p>
      {Art && (
        <div aria-hidden className="relative col-start-2 row-start-1 w-16 text-ink-soft sm:w-20 lg:row-end-3 lg:w-28 xl:w-32">
          <div className="absolute -inset-14 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:14px_14px] opacity-65 [mask-image:radial-gradient(ellipse,black,transparent_72%)]" />
          <div className="relative [&>svg]:h-auto [&>svg]:w-full motion-safe:transition-transform motion-safe:duration-300 motion-safe:group-hover:-translate-y-1 motion-safe:group-hover:rotate-3">
            <Art />
          </div>
        </div>
      )}
    </Link>
  );
}

function BugGuide({ item }: { item: ContentItem }) {
  const Icon = bugIcons[item.tag ?? ""] ?? BugIcon;
  return (
    <Link
      href={canonicalFor(guidesCollection, item)}
      className="group grid grid-cols-[1fr_auto] items-center gap-x-4 gap-y-2 py-5 sm:grid-cols-[8.5rem_1fr_auto] lg:grid-cols-[9rem_18rem_1fr_auto] lg:gap-x-6 lg:py-6"
    >
      <span className="flex items-center gap-2.5 font-mono text-code text-muted sm:row-start-1 sm:row-end-3 lg:row-end-2">
        <Icon size={21} aria-hidden className="text-ink-soft transition-colors group-hover:text-accent-ink" />
        {item.tag}
      </span>
      <h3 className="col-start-1 text-[18px] leading-snug transition-colors group-hover:text-accent-ink group-focus-visible:text-accent-ink sm:col-start-2">{item.title}</h3>
      <p className="col-span-2 text-balance text-body-sm text-muted sm:col-span-1 sm:col-start-2 lg:col-start-3 lg:text-body">{item.description}</p>
      <span className="col-start-2 row-start-1 flex justify-end sm:col-start-3 sm:row-end-3 lg:col-start-4 lg:row-end-2">
        <GuideArrow />
      </span>
    </Link>
  );
}

export default function GuidesIndex() {
  return (
    <>
      <div data-scroll-sketches className="relative isolate pt-10 text-center sm:pt-14 lg:pt-16">
        <GuideSketches />
        <Container>
          <Eyebrow>{guidesPage.eyebrow}</Eyebrow>
          <h1 className="mx-auto mt-6 max-w-[15em] text-balance text-[clamp(32px,5.4vw,56px)] leading-[1.09] tracking-[-0.035em]">
            <UnderlinedTitle title={guidesPage.title} words={2} double />
          </h1>
          <p className="mx-auto mt-6 max-w-2xl text-balance text-muted sm:text-body-lg">{guidesPage.intro}</p>
        </Container>
      </div>
      <Container className="pb-16 sm:pb-24">
        {guidesCollection.groups.map((group, index) => {
          const starter = index === 0;
          const Guide = starter ? StarterGuide : BugGuide;
          return (
            <section key={group.title} className="mt-12 sm:mt-14">
              <h2 className="text-headline-mobile">{group.title}</h2>
              <ul className={cn(
                "mt-5",
                starter ? "card-scale grid gap-4 md:grid-cols-2 lg:gap-6" : "divide-y divide-border-strong border-y border-border-strong",
              )}>
                {group.items.map((item) => (
                  // An odd last card fills its row.
                  <li key={item.slug} className={starter ? "md:last:odd:col-span-2" : undefined}>
                    <Guide item={item} />
                  </li>
                ))}
              </ul>
            </section>
          );
        })}
      </Container>
    </>
  );
}
