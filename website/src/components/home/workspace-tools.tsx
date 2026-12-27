"use client";

import { useState } from "react";
import { ExamplePicker } from "./example-picker";
import { ProDocsLink } from "@/components/content/pro-docs-link";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { workspaceTools } from "@/data/workspace";
import { WorkspaceExample, WorkspaceIcon } from "./workspace-examples";

export function WorkspaceTools() {
  const [python, setPython] = useState(true);
  return (
    <section aria-labelledby="workspace-tools" className="pb-14 pt-8 lg:pb-24">
      <Container>
        <SectionIntro id="workspace-tools" eyebrow="Pro workspace" title="Explore a bug." underlineLast={1}>
          Try a fix, compare two versions or find the same error in production. Start with a shared reproduction.
        </SectionIntro>
        <div className="mt-6 flex justify-center">
          <ExamplePicker python={python} onChange={setPython} />
        </div>
        <div className="mx-auto mt-6 max-w-5xl divide-y divide-border-strong sm:mt-10">
          {workspaceTools.map(({ slug, title, headline, description }) => (
            <article key={slug} id={slug} className="grid scroll-mt-20 items-center py-8 md:grid-cols-2 md:gap-12 md:py-12 lg:gap-20">
              <div>
                <p className="flex items-center gap-2.5 text-label text-ink-soft">
                  <WorkspaceIcon slug={slug} /> {title}
                </p>
                <h3 className="mt-4 text-balance text-headline-mobile lg:text-[32px] lg:leading-tight">{headline}</h3>
                <p className="mt-3 text-pretty text-muted">{description}</p>
                <ProDocsLink slug={slug} title={title} />
              </div>
              <WorkspaceExample python={python} slug={slug} title={title} />
            </article>
          ))}
        </div>
      </Container>
    </section>
  );
}
