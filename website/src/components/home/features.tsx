import { ArrowDownIcon, ArrowRightIcon, ArrowRightDownIcon, ArrowUpIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { featureArt, featureIcons } from "@/components/illustrations/features";
import { overviewArt } from "@/components/illustrations/pro-overview";
import { Container } from "@/components/ui/container";
import { SectionIntro, UnderlinedTitle } from "@/components/ui/section-heading";
import { coreFeatures, featuresSection, moreFeatures, proOverview } from "@/data/features";

function FeatureTitle({ title, page = false }: { title: string; page?: boolean }) {
  const Arrow = page ? ArrowRightIcon : ArrowRightDownIcon;
  return (
    <h3 className="flex items-center justify-between gap-2 text-[17px] leading-tight tracking-tight sm:text-[18px] min-[1140px]:text-[length:calc(1.25*var(--card-unit))]">
      {title}
      <Arrow
        aria-hidden
        size={18}
        className="shrink-0 text-muted transition duration-200 group-hover:text-accent-ink group-focus-visible:text-accent-ink motion-safe:group-hover:translate-x-0.5 motion-safe:group-hover:translate-y-0.5"
      />
    </h3>
  );
}

export function Features() {
  return (
    <section id="features" aria-labelledby="features-title" className="pb-14 pt-16 sm:pb-20 lg:pt-20">
      <Container>
        <SectionIntro
          id="features-title"
          eyebrow={featuresSection.eyebrow}
          title={featuresSection.title}
          className="[&>p]:text-balance"
        >
          {featuresSection.intro}{" "}
          <a
            href="#pro-features"
            className="group inline-flex items-center gap-1 whitespace-nowrap font-semibold text-ink underline decoration-accent decoration-2 underline-offset-4 hover:text-accent-ink"
          >
            {featuresSection.explorePro}
            <ArrowDownIcon size={16} aria-hidden className="transition-transform motion-safe:group-hover:translate-y-0.5" />
          </a>
        </SectionIntro>

        <div className="mt-10 sm:mt-12">
          <ul className="card-scale grid gap-4 md:grid-cols-3 lg:gap-6">
            {coreFeatures.map(({ id, title, description }) => {
              const Art = featureArt[id];
              return (
                <li key={id}>
                  <a
                    href={`#${id}`}
                    className="group flex h-full flex-col overflow-hidden rounded-xl border border-border bg-panel transition-colors hover:border-border-strong dark:bg-linear-to-b dark:from-surface dark:to-panel dark:to-60% dark:hover:border-accent-line"
                  >
                    <div className="relative flex h-32 items-center justify-center lg:h-36" aria-hidden>
                      <div className="absolute inset-0 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:14px_14px] opacity-60 [mask-image:linear-gradient(black_40%,transparent)]" />
                      <Art />
                    </div>
                    <div className="px-5 pb-6 pt-2 lg:px-6">
                      <FeatureTitle title={title} />
                      <p className="mt-2 text-pretty text-body-sm text-muted lg:text-body">{description}</p>
                    </div>
                  </a>
                </li>
              );
            })}
          </ul>
        </div>

        <ul className="card-scale mt-5 grid sm:grid-cols-2 sm:gap-x-7 lg:gap-x-12">
          {moreFeatures.map(({ id, href, title }) => {
            const Icon = featureIcons[id];
            return (
              <li key={id} className="border-b border-border-strong">
                <a
                  href={href}
                  className="group flex h-full items-center gap-3 py-3 sm:py-4 min-[1140px]:px-2"
                >
                  <Icon />
                  <div className="min-w-0 flex-1">
                    <FeatureTitle title={title} page={href.startsWith("/")} />
                  </div>
                </a>
              </li>
            );
          })}
        </ul>

        <div id="pro-features" className="mt-14 flex scroll-mt-6 items-center justify-between gap-4 sm:mt-20">
          <h2 className="text-[30px] leading-tight tracking-tight sm:text-[40px]" id="pro-overview-title">
            <UnderlinedTitle title="Repro Pro" double />
          </h2>
          <Link href="/pricing" className="inline-flex min-h-11 items-center gap-2 text-label hover:text-accent-ink">
            {featuresSection.pro}
            <ArrowRightIcon size={16} aria-hidden />
          </Link>
        </div>
        <ul aria-labelledby="pro-overview-title" className="card-scale mt-6 grid sm:grid-cols-2 sm:gap-x-8 sm:gap-y-4 lg:grid-cols-3 lg:gap-x-10">
          {proOverview.map(({ slug, title, summary }) => {
            const Art = overviewArt[slug];
            return (
              <li key={slug} className="border-b border-border-strong transition-colors hover:border-accent">
                <a href={`#${slug}`} className="group flex h-full items-center gap-3 py-5 sm:flex-col sm:gap-4 sm:pb-6">
                  <div className="relative flex w-[30%] shrink-0 justify-center sm:w-full">
                    <div aria-hidden className="absolute inset-0 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:14px_14px] opacity-60 [mask-image:radial-gradient(ellipse,black_40%,transparent_75%)]" />
                    <Art />
                  </div>
                  <div className="min-w-0 flex-1 sm:w-full">
                    <FeatureTitle title={title} />
                    <p className="mt-2 text-pretty text-body-sm text-muted lg:text-body">{summary}</p>
                  </div>
                </a>
              </li>
            );
          })}
        </ul>

        <div className="mt-8 flex flex-wrap items-center justify-center gap-x-7 gap-y-2 text-label">
          <a href="#scan" className="hidden min-h-11 items-center gap-2 hover:text-accent-ink md:inline-flex">
            {featuresSection.demo}
            <ArrowUpIcon size={16} aria-hidden />
          </a>
          <a href="#results" className="inline-flex min-h-11 items-center gap-2 hover:text-accent-ink">
            {featuresSection.results}
            <ArrowDownIcon size={16} aria-hidden />
          </a>
        </div>
      </Container>
    </section>
  );
}
