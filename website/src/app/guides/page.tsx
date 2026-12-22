import type { Metadata } from "next";

import { Badge } from "@/components/ui/badge";
import { Card } from "@/components/ui/card";
import { Container } from "@/components/ui/container";
import { Eyebrow } from "@/components/ui/section-heading";
import { hrefFor } from "@/lib/content";
import { guidesCollection } from "@/lib/collections";
import { guidesPage } from "@/data/pages";

export const metadata: Metadata = {
  ...guidesPage.meta,
  alternates: { canonical: "/guides" },
};

export default function GuidesIndex() {
  return (
    <Container className="py-12 sm:py-20">
      <Eyebrow>{guidesPage.eyebrow}</Eyebrow>
      <h1 className="mt-4 text-display-mobile sm:text-display">{guidesPage.title}</h1>
      <p className="mt-5 max-w-2xl text-body-lg text-muted">{guidesPage.intro}</p>
      {guidesCollection.groups.map((group) => (
        <section key={group.title} className="mt-16">
          <h2 className="text-headline-mobile">{group.title}</h2>
          <div className="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {group.items.map((item) => (
              <Card
                key={item.slug}
                href={hrefFor(guidesCollection, item)}
                title={item.title}
                description={item.description}
                eyebrow={item.tag && <Badge className="self-start">{item.tag}</Badge>}
              />
            ))}
          </div>
        </section>
      ))}
    </Container>
  );
}
