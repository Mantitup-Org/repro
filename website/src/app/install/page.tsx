import { CheckCircleIcon } from "@solar-icons/react/linear";
import type { Metadata } from "next";

import { requirements } from "@/data/install";
import { installPage } from "@/data/pages";
import { RichText } from "@/components/ui/rich-text";
import { InstallMethods } from "@/components/install/install-methods";
import { Callout } from "@/components/ui/callout";
import { Card } from "@/components/ui/card";
import { Container } from "@/components/ui/container";
import { Eyebrow } from "@/components/ui/section-heading";

export const metadata: Metadata = {
  ...installPage.meta,
  alternates: { canonical: "/install" },
};

export default function InstallPage() {
  return (
    <Container className="grid gap-12 py-12 sm:py-20 lg:grid-cols-[minmax(0,1fr)_320px]">
      <div className="min-w-0">
        <Eyebrow>{installPage.eyebrow}</Eyebrow>
        <h1 className="mt-4 text-display-mobile sm:text-display">{installPage.title}</h1>
        <p className="mt-5 max-w-2xl text-body-lg text-muted">{installPage.intro}</p>
        <div className="mt-8 max-w-2xl">
          <Callout type="warning" title={installPage.npm.title}>
            <p>{installPage.npm.body}</p>
          </Callout>
        </div>
        <div className="mt-12">
          <InstallMethods />
        </div>
        <Callout type="tip" title={installPage.check.title}>
          <p>
            <RichText text={installPage.check.body} />
          </p>
        </Callout>
      </div>
      <aside className="space-y-3 lg:pt-28">
        <div className="rounded-lg border border-border bg-white p-6">
          <h2 className="text-label-lg">{installPage.requirements}</h2>
          <ul className="mt-4 space-y-3 text-body-sm text-ink-soft">
            {requirements.map((item) => (
              <li key={item} className="flex gap-2.5">
                <CheckCircleIcon size={16} className="mt-px flex-none text-muted" aria-hidden />
                {item}
              </li>
            ))}
          </ul>
        </div>
        <Card
          href={installPage.details.href}
          title={installPage.details.title}
          description={installPage.details.description}
        />
      </aside>
    </Container>
  );
}
