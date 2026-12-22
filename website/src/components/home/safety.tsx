import type { ComponentType } from "react";

import { safetyPoints, safetySection } from "@/data/safety";
import type { SafetyPoint } from "@/types/safety";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { CopyArt, LocalArt, SecretsArt } from "@/components/illustrations/safety";
import { Reveal, RevealGroup, RevealItem } from "@/components/motion/reveal";

const art: Record<SafetyPoint["id"], ComponentType> = {
  copy: CopyArt,
  secrets: SecretsArt,
  local: LocalArt,
};

export function Safety() {
  return (
    <section className="py-20 lg:py-28">
      <Container>
        <Reveal>
          <SectionIntro eyebrow={safetySection.eyebrow} title={safetySection.title}>
            {safetySection.intro}
          </SectionIntro>
        </Reveal>
        <RevealGroup className="mt-16 grid gap-14 md:grid-cols-3 md:gap-10">
          {safetyPoints.map(({ id, title, description }, index) => {
            const Art = art[id];
            return (
            <RevealItem key={title} className="group">
              <div className="flex items-center gap-4">
                <span className="font-mono text-code text-muted">{String(index + 1).padStart(2, "0")}</span>
                <span className="h-px flex-1 bg-border transition-colors duration-300 group-hover:bg-ink" />
              </div>
              <div className="mt-10 flex h-40 items-center justify-center transition-transform duration-500 ease-out group-hover:-translate-y-1 sm:h-44">
                <Art />
              </div>
              <h3 className="mt-10 text-headline-mobile font-medium">{title}</h3>
              <p className="mt-3 text-muted">{description}</p>
            </RevealItem>
            );
          })}
        </RevealGroup>
      </Container>
    </section>
  );
}
