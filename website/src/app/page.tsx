import { FailureKinds } from "@/components/home/failure-kinds";
import { Hero } from "@/components/home/hero";
import { OutputPreview } from "@/components/home/output-preview";
import { Process } from "@/components/home/process";
import { Results } from "@/components/home/results";
import { Safety } from "@/components/home/safety";
import { TerminalPreview } from "@/components/home/terminal-preview";
import { WhyRepro } from "@/components/home/why-repro";

export default function HomePage() {
  return (
    <>
      <Hero />
      <TerminalPreview />
      <FailureKinds />
      <WhyRepro />
      <Process />
      <OutputPreview />
      <Safety />
      <Results />
    </>
  );
}
