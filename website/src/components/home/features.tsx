import { ArrowDownIcon, ArrowRightDownIcon, ArrowUpIcon } from "@solar-icons/react/linear";

import { featureArt, featureIcons } from "@/components/illustrations/features";
import { Reveal } from "@/components/motion/reveal";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { coreFeatures, featuresSection, moreFeatures } from "@/data/features";

function FeatureTitle({ title }: { title: string }) {
  return (
    <h3 className="flex items-center justify-between gap-2 text-[17px] leading-tight tracking-tight sm:text-[18px] min-[1140px]:text-[20px]">
      {title}
      <ArrowRightDownIcon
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
        <Reveal>
          <SectionIntro
            id="features-title"
            eyebrow={featuresSection.eyebrow}
            title={featuresSection.title}
            className="[&>p]:text-balance"
          >
            {featuresSection.intro}
          </SectionIntro>
        </Reveal>

        <Reveal className="mt-10 sm:mt-12">
          <ul className="grid gap-4 md:grid-cols-3 lg:gap-6">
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
        </Reveal>

        <Reveal>
          <ul className="mt-5 grid sm:grid-cols-2 sm:gap-x-7 lg:grid-cols-3 lg:gap-x-6">
            {moreFeatures.map(({ id, anchor, title }) => {
              const Icon = featureIcons[id];
              return (
                <li key={id} className="border-b border-border-strong">
                  <a
                    href={`#${anchor}`}
                    className="group flex h-full items-center gap-3 py-3 sm:py-4 min-[1140px]:px-2"
                  >
                    <Icon />
                    <div className="min-w-0 flex-1">
                      <FeatureTitle title={title} />
                    </div>
                  </a>
                </li>
              );
            })}
          </ul>
        </Reveal>

        <div className="mt-8 flex flex-wrap items-center justify-center gap-x-7 gap-y-2 text-label">
          <a href="#scan" className="inline-flex min-h-11 items-center gap-2 hover:text-accent-ink">
            {featuresSection.demo}
            <ArrowUpIcon size={16} aria-hidden />
          </a>
          <a href="#pro" className="inline-flex min-h-11 items-center gap-2 hover:text-accent-ink">
            {featuresSection.pro}
            <ArrowDownIcon size={16} aria-hidden />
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
