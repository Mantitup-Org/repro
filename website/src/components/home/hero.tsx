import { HeroSketches } from "@/components/illustrations/background";
import { hero } from "@/data/hero";
import { ButtonLink } from "@/components/ui/button";
import { Command } from "@/components/ui/command";
import { Container } from "@/components/ui/container";
import { Eyebrow } from "@/components/ui/section-heading";
import { Reveal } from "@/components/motion/reveal";

/** The headline, the command to try and the ways in. The terminal follows it. */
export function Hero() {
  return (
    <section data-hero className="relative isolate">
      <HeroSketches />
      <Container className="flex flex-col items-center pb-14 pt-20 text-center sm:pt-28 lg:pt-36">
        <Reveal>
          <Eyebrow>{hero.eyebrow}</Eyebrow>
        </Reveal>
        <Reveal delay={0.06}>
          <h1 className="mt-7 max-w-4xl text-hero-mobile sm:text-hero">{hero.title}</h1>
        </Reveal>
        <Reveal delay={0.12}>
          <p className="mx-auto mt-6 max-w-3xl text-body-lg text-muted sm:text-pretty">{hero.intro}</p>
        </Reveal>
        <Reveal delay={0.18} className="mt-10 max-w-full">
          <Command command={hero.command} />
        </Reveal>
        <Reveal delay={0.24} className="mt-5">
          {/* The header shows its own Get started button once these have scrolled past it. */}
          <div data-hero-cta className="flex flex-wrap justify-center gap-3">
            <ButtonLink href={hero.primary.href}>
              {hero.primary.label}
            </ButtonLink>
            <ButtonLink href={hero.secondary.href} variant="secondary">
              {hero.secondary.label}
            </ButtonLink>
          </div>
        </Reveal>
      </Container>
    </section>
  );
}
