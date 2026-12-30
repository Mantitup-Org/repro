import type { Metadata } from "next";

import { ProjectMap } from "@/components/case-study/project-map";
import {
  Agents,
  Closing,
  History,
  LargeCodebases,
  PaperPreview,
  Reductions,
  Story,
  Systems,
  Trouble,
} from "@/components/case-study/sections";
import { CaseStudySketches, LongPageSketches } from "@/components/illustrations/background";
import { ButtonLink } from "@/components/ui/button";
import { Container } from "@/components/ui/container";
import { Eyebrow, UnderlinedTitle } from "@/components/ui/section-heading";
import { caseStudyPage } from "@/data/case-study";
import { paper } from "@/data/paper";
import { JsonLd } from "@/components/seo/json-ld";
import { pageAt } from "@/lib/pages";
import { articleData, breadcrumbs, metadataOf } from "@/lib/seo";

export const metadata: Metadata = metadataOf("/case-study", "article");

export default function CaseStudyPage() {
  return (
    <>
      <JsonLd
        data={[
          articleData(pageAt("/case-study"), caseStudyPage.title),
          breadcrumbs({ name: caseStudyPage.eyebrow, path: "/case-study" }),
        ]}
      />
      <div className="relative isolate pt-10 text-center sm:pt-14 lg:pt-16">
        <CaseStudySketches />
        <Container>
          <Eyebrow>{caseStudyPage.eyebrow}</Eyebrow>
          <h1 className="mx-auto mt-6 max-w-[15em] text-balance text-[clamp(32px,5.4vw,56px)] leading-[1.09] tracking-[-0.035em]">
            <UnderlinedTitle title={caseStudyPage.title} words={2} double />
          </h1>
          <p className="mx-auto mt-6 max-w-2xl text-balance text-muted sm:text-body-lg">{caseStudyPage.intro}</p>
          <div className="mt-6 flex flex-wrap justify-center gap-3">
            <ButtonLink href="#reductions">Explore the bug lab</ButtonLink>
            <ButtonLink href={paper.href} variant="secondary">{paper.read}</ButtonLink>
          </div>
        </Container>
      </div>
      <Container className="mt-8 sm:mt-10">
        <ProjectMap />
      </Container>
      <Story />
      <Reductions />
      <History />
      <Trouble />
      <Systems />
      <LargeCodebases />
      <Agents />
      <PaperPreview />
      <Closing />
      <LongPageSketches className="top-80" />
    </>
  );
}
