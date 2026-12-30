"use client";

import { useEffect } from "react";

import { PricingSketches } from "@/components/illustrations/pricing";
import { Button } from "@/components/ui/button";
import { Container } from "@/components/ui/container";
import { Eyebrow, UnderlinedTitle } from "@/components/ui/section-heading";
import { pricingStatus } from "@/data/pricing";
import { loadPricing, usePricing } from "@/lib/pricing";
import type { PricingContent } from "@/types/pricing";
import { compareId, Comparison } from "./comparison";
import { Plans } from "./plans";

const introClasses = "pb-[clamp(2rem,6svh,3rem)] pt-[clamp(4.25rem,10svh,5rem)] text-center short:pb-7 short:pt-9";

export function Pricing() {
  const pricing = usePricing();
  const ready = pricing.status === "ready";

  // The browser looked for #compare before it was on the page.
  useEffect(() => {
    if (ready && window.location.hash === `#${compareId}`) document.getElementById(compareId)?.scrollIntoView();
  }, [ready]);

  if (pricing.status === "failed") return <Failed />;
  return (
    <>
      <section data-hero aria-labelledby={ready ? "pricing-title" : undefined} aria-busy={!ready}>
        {ready ? <Hero content={pricing.content} /> : <Placeholder />}
      </section>
      {ready && (
        <>
          <Comparison compare={pricing.content.compare} groups={pricing.content.groups} />
          <Closing closing={pricing.content.closing} />
        </>
      )}
    </>
  );
}

function Hero({ content: { page, plans } }: { content: PricingContent }) {
  return (
    <>
      <div className="relative isolate">
        <PricingSketches />
        <Container className={introClasses}>
          <Eyebrow>{page.eyebrow}</Eyebrow>
          <h1
            id="pricing-title"
            className="mx-auto mt-5 max-w-[11em] text-balance text-hero-mobile sm:max-w-none sm:text-[clamp(2.625rem,5.4vw,4rem)] short:mt-3 short:text-[clamp(3rem,7svh,3.5rem)]"
          >
            <UnderlinedTitle title={page.title} double />
          </h1>
          <p className="mx-auto mt-5 max-w-3xl text-balance text-muted sm:text-body-lg short:mt-3">{page.intro}</p>
        </Container>
      </div>
      <Plans plans={plans} compareLabel={page.compareLabel} />
    </>
  );
}

function Closing({ closing }: { closing: PricingContent["closing"] }) {
  return (
    <section className="pb-16 sm:pb-24">
      <Container>
        <div className="mx-auto max-w-2xl text-center">
          <h2 className="text-headline-mobile sm:text-headline">
            <UnderlinedTitle title={closing.title} />
          </h2>
          <p className="mt-4 text-balance text-muted">{closing.body}</p>
        </div>
      </Container>
    </section>
  );
}

/** The shape of the hero, for someone who opens this page first. */
function Placeholder() {
  return (
    <div>
      <h1 className="sr-only">{pricingStatus.heading}</h1>
      <p role="status" className="sr-only">{pricingStatus.loading}</p>
      <noscript>
        <p className="mx-auto max-w-reading px-gutter pt-10 text-center">{pricingStatus.withoutScripts}</p>
      </noscript>
      <div aria-hidden className="motion-safe:animate-pulse noscript:hidden">
        <div className="relative isolate">
          <PricingSketches />
          <Container className={introClasses}>
            <div className="mx-auto h-4 w-16 rounded-full bg-border" />
            <div className="mx-auto mt-6 h-24 max-w-3xl rounded-xl bg-border sm:h-16 short:mt-4" />
            <div className="mx-auto mt-6 h-28 max-w-2xl rounded-xl bg-border sm:h-14 short:mt-4" />
          </Container>
        </div>
        <Container className="pb-24">
          <div className="card-scale mx-auto grid max-w-[480px] gap-5 md:max-w-[calc(60*var(--card-unit))] md:grid-cols-2 lg:gap-6">
            <div className="h-115 rounded-xl border border-border bg-panel" />
            <div className="h-[460px] rounded-xl border border-border bg-panel" />
          </div>
        </Container>
      </div>
    </div>
  );
}

function Failed() {
  return (
    <section role="alert" className="py-28 text-center sm:py-40">
      <Container>
        <h1 className="text-headline-mobile sm:text-headline">{pricingStatus.failedTitle}</h1>
        <p className="mt-4 text-muted">{pricingStatus.failedBody}</p>
        <Button type="button" onClick={loadPricing} className="mt-6">{pricingStatus.retry}</Button>
      </Container>
    </section>
  );
}
