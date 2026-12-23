import { ArrowRightIcon, CodeFileIcon, LockIcon, MonitorIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { safetyPoints, safetySection } from "@/data/safety";
import { Container } from "@/components/ui/container";
import { RichText } from "@/components/ui/rich-text";
import { SectionIntro } from "@/components/ui/section-heading";
import { SafetyArt } from "@/components/illustrations/safety";
import { Reveal, RevealGroup, RevealItem } from "@/components/motion/reveal";

const icons = { copy: CodeFileIcon, secrets: LockIcon, local: MonitorIcon };

export function Safety() {
  return (
    <section id="safety" aria-labelledby="safety-title" className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro id="safety-title" eyebrow={safetySection.eyebrow} title={safetySection.title}>
            {safetySection.intro}
          </SectionIntro>
        </Reveal>
        <div className="mt-10 grid items-center gap-8 md:mt-16 md:grid-cols-[0.9fr_1.1fr] lg:gap-20">
          <Reveal className="relative mx-auto w-full max-w-[320px] md:max-w-none">
            <div aria-hidden className="absolute inset-0 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-size-[16px_16px] [mask-image:radial-gradient(ellipse,black_40%,transparent_74%)]" />
            <SafetyArt />
          </Reveal>
          <RevealGroup>
            {safetyPoints.map(({ id, title, description }) => {
              const Icon = icons[id];
              return (
                <RevealItem key={id} className="flex gap-4 border-b border-border py-6 first:pt-0 lg:gap-5">
                  <Icon size={25} aria-hidden className="mt-0.5 shrink-0 text-accent-ink" />
                  <div>
                    <h3 className="text-[21px] leading-tight lg:text-[24px]">{title}</h3>
                    <p className="mt-2 text-muted"><RichText text={description} /></p>
                  </div>
                </RevealItem>
              );
            })}
            <RevealItem>
              <Link href="/docs/safety" className="group mt-6 inline-flex items-center gap-2 text-label hover:text-accent-ink">
                {safetySection.more}
                <ArrowRightIcon size={18} aria-hidden className="transition-transform motion-safe:group-hover:translate-x-1" />
              </Link>
            </RevealItem>
          </RevealGroup>
        </div>
      </Container>
    </section>
  );
}
