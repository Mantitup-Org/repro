import Image from "next/image";

import { HeroSketches } from "@/components/illustrations/background";
import { hero } from "@/data/hero";
import { cn } from "@/lib/cn";
import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import { Container } from "@/components/ui/container";
import { UnderlinedTitle } from "@/components/ui/section-heading";

function HeroEyebrow() {
  return (
    <div className="flex items-center text-[12px] min-[380px]:text-[13px] sm:text-[15px]">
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
        {hero.eyebrow}
      </span>
      <span aria-hidden className="mx-1.5 font-bold text-accent sm:mx-3">·</span>
      <HeroLanguages />
    </div>
  );
}

function HeroLanguages() {
  return (
    <ul aria-label="Languages" className="flex items-center">
      {hero.languages.map(({ name, icon, soon }) => (
        <li
          key={icon}
          tabIndex={soon ? 0 : undefined}
          className="group relative grid h-10 w-7 place-items-center rounded-md focus-visible:outline-2 focus-visible:outline-accent min-[360px]:w-8 sm:w-10 nth-4:ml-2 nth-4:before:absolute nth-4:before:-left-1 nth-4:before:h-5 nth-4:before:w-px nth-4:before:bg-border"
        >
          <Image
            src={`/languages/${icon}.svg`}
            width={48}
            height={48}
            unoptimized
            alt={name}
            className={cn(
              icon === "go" ? "size-7 min-[360px]:size-8 sm:size-10" : "size-5 min-[360px]:size-6 sm:size-7",
              soon && "opacity-40 grayscale",
            )}
          />
          {soon && (
            <span className="pointer-events-none absolute bottom-full mb-1 whitespace-nowrap rounded-md bg-ink px-2.5 py-1 text-[12px] font-semibold text-panel opacity-0 transition-opacity group-hover:opacity-100 group-focus:opacity-100 group-active:opacity-100 max-sm:right-0">
              Coming soon
            </span>
          )}
        </li>
      ))}
    </ul>
  );
}

function Headline() {
  return (
    <h1 className="mt-[clamp(1rem,3.2svh,1.75rem)] max-w-[12em] text-hero sm:text-balance">
      <UnderlinedTitle title={hero.title} double />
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
      <Container className="flex flex-col items-center pb-[clamp(3rem,6svh,4rem)] pt-[clamp(4.75rem,min(16vw,15svh),9rem)] text-center">
        <HeroEyebrow />
        <Headline />
        <p className="mx-auto mt-[clamp(1.25rem,2.1vw,1.75rem)] max-w-[43em] text-balance text-body-lg text-muted">{hero.intro}</p>
        <Command command={hero.command} className="mt-[clamp(1.25rem,4.4svh,2.5rem)]" />
        {/* The header shows its own Get started button once these have scrolled past it. */}
        <div data-hero-cta className="relative mt-5 flex flex-wrap justify-center gap-3 max-[360px]:[&>a]:px-3 max-[360px]:[&>a]:text-label">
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
      </Container>
    </section>
  );
}
