import { HeroSketches } from "@/components/illustrations/background";
import { hero } from "@/data/hero";
import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import { Container } from "@/components/ui/container";
import { Reveal } from "@/components/motion/reveal";

function HeroEyebrow() {
  return (
    <p className="text-[12px] leading-[16.8px] text-muted min-[380px]:text-[13px] sm:text-[15px]">
      <span className="relative whitespace-nowrap pl-[22px] font-semibold text-ink-soft sm:pl-7">
        <svg
          aria-hidden
          data-sketch
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          className="absolute left-0 top-1/2 size-4 -translate-y-1/2 -rotate-12 sm:size-5"
        >
          <path d="M6 7v10m0 0c0-8 12-3 12-11" />
          <circle cx="6" cy="4.5" r="2.7" className="fill-canvas" />
          <circle cx="18" cy="4.5" r="2.7" className="fill-accent" />
          <circle cx="6" cy="19.5" r="2.7" className="fill-accent" />
        </svg>
        {hero.eyebrow.label}
      </span>
      <span className="mx-1 font-semibold text-accent sm:mx-1.5"> · </span>
      <span className="whitespace-nowrap">{hero.eyebrow.detail}</span>
    </p>
  );
}

function Headline() {
  const lastWord = hero.title.lastIndexOf(" ") + 1;
  return (
    <h1 className="mt-7 max-w-4xl text-hero-mobile max-[340px]:text-balance sm:text-hero lg:text-balance">
      {hero.title.slice(0, lastWord)}
      <span className="relative isolate whitespace-nowrap">
        {hero.title.slice(lastWord)}
        <svg
          aria-hidden
          viewBox="0 0 500 30"
          preserveAspectRatio="none"
          className="pointer-events-none absolute -bottom-[0.06em] left-0 -z-10 h-[0.39em] w-full fill-accent"
        >
          <path d="M3 21C98 2 331-6 480 11Q503 14 495 21C366 7 147 11 6 26Q-2 27 3 21Z" />
          <path d="M249 21Q363 9 462 25Q466 28 460 28Q360 18 249 24Q244 23 249 21Z" />
        </svg>
      </span>
    </h1>
  );
}

function StartArrow() {
  return (
    <svg
      data-sketch
      aria-hidden
      viewBox="0 0 160 102"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      className="pointer-events-none absolute right-full bottom-1 mr-3 hidden w-28 text-ink-soft lg:block xl:w-40"
    >
      <path d="M9 6C-5 48 48 88 74 62C98 39 56 18 52 48C47 86 104 104 151 81" strokeDasharray="1 7" />
      <path d="M135 76Q146 78 155 79L146 94" strokeWidth="3" />
    </svg>
  );
}

/** The headline, the command to try and the ways in. */
export function Hero() {
  return (
    <section data-hero className="relative isolate">
      <HeroSketches />
      <Container className="flex flex-col items-center pb-14 pt-20 text-center sm:pt-28 lg:pt-36">
        <Reveal>
          <HeroEyebrow />
        </Reveal>
        <Reveal delay={0.06}>
          <Headline />
        </Reveal>
        <Reveal delay={0.12}>
          <p className="mx-auto mt-6 max-w-3xl text-body-lg text-muted sm:text-pretty">{hero.intro}</p>
        </Reveal>
        <Reveal delay={0.18} className="mt-10 max-w-full">
          <Command command={hero.command} />
        </Reveal>
        <Reveal delay={0.24} className="mt-5">
          {/* The header shows its own Get started button once these have scrolled past it. */}
          <div data-hero-cta className="relative flex flex-wrap justify-center gap-3">
            <StartArrow />
            <ButtonLink href={hero.primary.href}>
              {hero.primary.label}
            </ButtonLink>
            <ButtonLink href={hero.secondary.href} variant="secondary">
              {hero.secondary.label}
            </ButtonLink>
            <svg
              data-sketch
              aria-hidden
              viewBox="0 0 110 42"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              className="pointer-events-none absolute left-16 top-full mt-1 w-28 text-ink-soft lg:hidden"
            >
              <path d="M106 11C79 44 24 41 7 6" strokeDasharray="1 6" />
              <path d="M4 17 6 4l12 5" />
            </svg>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}
