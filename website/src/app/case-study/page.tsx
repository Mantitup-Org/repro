import type { Metadata } from "next";

import { ProjectMap } from "@/components/case-study/project-map";
import {
  Agents,
  Closing,
  History,
  LargeCodebases,
  Reductions,
  Story,
  Systems,
  Trouble,
} from "@/components/case-study/sections";
import { Container } from "@/components/ui/container";
import { Eyebrow, UnderlinedTitle } from "@/components/ui/section-heading";
import { caseStudyPage } from "@/data/case-study";

export const metadata: Metadata = {
  ...caseStudyPage.meta,
  alternates: { canonical: "/case-study" },
};

export default function CaseStudyPage() {
  return (
    <>
      <Container className="pt-10 text-center sm:pt-14 lg:pt-16">
        <Eyebrow>{caseStudyPage.eyebrow}</Eyebrow>
        <h1 className="mx-auto mt-6 max-w-[15em] text-balance text-[clamp(32px,5.4vw,56px)] leading-[1.09] tracking-[-0.035em]">
          <UnderlinedTitle title={caseStudyPage.title} words={2} double />
        </h1>
        <p className="mx-auto mt-6 max-w-2xl text-pretty text-muted sm:text-body-lg">{caseStudyPage.intro}</p>
        <div className="mt-10 text-left sm:mt-14">
          <ProjectMap />
        </div>
      </Container>
      <Story />
      <Reductions />
      <History />
      <Trouble />
      <Systems />
      <LargeCodebases />
      <Agents />
      <Closing />
    </>
  );
}
