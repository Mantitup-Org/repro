import { FailureKinds } from "@/components/home/failure-kinds";
import { Hero } from "@/components/home/hero";
import { OutputPreview } from "@/components/home/output-preview";
import { Process } from "@/components/home/process";
import { Results } from "@/components/home/results";
import { Safety } from "@/components/home/safety";
import { TerminalPreview } from "@/components/home/terminal-preview";
import { Tools } from "@/components/home/tools";
import { WhyRepro } from "@/components/home/why-repro";
import { SectionSketch } from "@/components/illustrations/background";

export default function HomePage() {
  return (
    <>
      <Hero />
      <TerminalPreview />
      <FailureKinds />
      <SectionSketch kind="branch" />
      <WhyRepro />
      <Process />
      <OutputPreview />
      <SectionSketch kind="lens" />
      <Tools />
      <Safety />
      <SectionSketch kind="bug" />
      <Results />
    </>
  );
}
