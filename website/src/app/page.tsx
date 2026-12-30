import { WorkspaceTools } from "@/components/home/workspace-tools";
import { FailureKinds } from "@/components/home/failure-kinds";
import { Features } from "@/components/home/features";
import { Hero } from "@/components/home/hero";
import { OutputPreview } from "@/components/home/output-preview";
import { Process } from "@/components/home/process";
import { ProFeatures } from "@/components/home/pro-features";
import { Results } from "@/components/home/results";
import { Safety } from "@/components/home/safety";
import { TerminalPreview } from "@/components/home/terminal-preview";
import { Tools } from "@/components/home/tools";
import { SectionSketch } from "@/components/illustrations/background";
import { JsonLd } from "@/components/seo/json-ld";
import { homeData, metadataOf } from "@/lib/seo";

export const metadata = metadataOf("/");

export default function HomePage() {
  return (
    <>
      <JsonLd data={homeData()} />
      <Hero />
      <TerminalPreview />
      <Features />
      <FailureKinds />
      <SectionSketch kind="branch" />
      <Process />
      <OutputPreview />
      <SectionSketch kind="lens" />
      <Tools />
      <ProFeatures />
      <WorkspaceTools />
      <Safety />
      <SectionSketch kind="bug" />
      <Results />
    </>
  );
}
