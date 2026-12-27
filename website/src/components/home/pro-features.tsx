"use client";

import {
  ArrowRightIcon,
  CheckIcon,
  ClockCircleIcon,
  FolderCodeIcon,
  LockIcon,
} from "@solar-icons/react/linear";
import Link from "next/link";
import { useState } from "react";
import { ExamplePicker } from "./example-picker";

import { AutoplayControl, useFeatureTabs } from "@/components/home/feature-tabs";
import { proArt } from "@/components/illustrations/pro";
import { Container } from "@/components/ui/container";
import { SectionIntro } from "@/components/ui/section-heading";
import { proFeatures, proSection, type ProFeature } from "@/data/pro-features";
import { cn } from "@/lib/cn";

const previews = { share: Share, review: Review, test: RegressionTest, ci: History };

export function ProFeatures() {
  const [python, setPython] = useState(true);
  const { selected, getTabProps, tabListProps, panelProps, autoplay } = useFeatureTabs(proFeatures.length);
  return (
    <section id="pro" aria-labelledby="pro-title" className="py-section short:pt-14">
      <Container>
        <SectionIntro
          id="pro-title"
          eyebrow={proSection.eyebrow}
          title={proSection.title}
          underlineLast={2}
          className="[&>p]:text-balance"
        >
          {proSection.intro}
          <span className="hidden md:inline"> {proSection.previewIntro}</span>
        </SectionIntro>

        <div className="mt-6 flex justify-center">
          <ExamplePicker python={python} onChange={setPython} />
        </div>
        <div className="mx-auto mt-8 max-w-5xl">
          <div
            {...tabListProps}
            aria-label={proSection.tabsLabel}
            className="grid grid-cols-2 gap-y-6 sm:grid-cols-4"
          >
            {proFeatures.map((feature, index) => {
              const Art = proArt[feature.id];
              return (
                <button
                  key={feature.id}
                  type="button"
                  {...getTabProps(index)}
                  className="group relative flex flex-col items-center gap-3 py-1 text-label text-muted transition-colors hover:text-ink aria-selected:text-ink sm:text-label-lg lg:gap-5 lg:text-[18px]"
                >
                  <span className="relative flex w-full justify-center">
                    <span className="w-[74%] opacity-75 transition duration-300 group-hover:opacity-100 group-aria-selected:opacity-100 motion-safe:group-hover:-translate-y-1 motion-safe:group-aria-selected:scale-110">
                      <Art />
                    </span>
                    {index < proFeatures.length - 1 && (
                      <svg
                        aria-hidden
                        viewBox="0 0 100 32"
                        fill="none"
                        className={cn(
                          "pointer-events-none absolute top-1/2 left-full w-[30%] -translate-x-1/2 -translate-y-1/2 stroke-subtle",
                          index % 2 === 1 && "max-sm:hidden -scale-y-100",
                        )}
                        strokeWidth="1.6"
                        strokeLinecap="round"
                      >
                        <path d="M3 24Q46-10 95 21" strokeDasharray="3 6" />
                        <path d="m92 10 4 12-13 1" />
                      </svg>
                    )}
                  </span>
                  <span className="relative pb-2">
                    {feature.title}
                    <svg
                      aria-hidden
                      viewBox="0 0 140 8"
                      preserveAspectRatio="none"
                      className="absolute bottom-0 left-0 h-2 w-full scale-x-0 fill-accent transition-transform duration-300 ease-out group-aria-selected:scale-x-100"
                    >
                      <path d="M1 6Q53-2 135 3Q144 5 134 6Q60 3 2 8Z" />
                    </svg>
                  </span>
                </button>
              );
            })}
          </div>

          {/* Hidden examples keep their space. Only the incoming text fades in. */}
          <div {...panelProps} className="mx-auto mt-8 grid max-w-4xl focus-visible:outline-offset-8 md:mt-10 lg:mt-14 short:mt-9">
            {proFeatures.map((feature, index) => (
              <div
                key={feature.id}
                inert={selected !== index}
                aria-hidden={selected !== index}
                className={cn(
                  "col-start-1 row-start-1 min-w-0 md:grid md:grid-cols-2 md:gap-x-12 lg:gap-x-20",
                  selected === index ? "opacity-100 transition-opacity duration-300" : "invisible opacity-0",
                )}
              >
                <Example feature={feature} python={python} />
              </div>
            ))}
          </div>

          <div className="mx-auto mt-4 flex max-w-4xl flex-wrap items-center justify-between gap-x-4 max-sm:justify-center md:mt-7 md:gap-x-6">
            <Link href="/pricing" className="group inline-flex min-h-12 items-center gap-2 text-label-lg hover:text-accent-ink">
              {proSection.pricing}
              <ArrowRightIcon size={18} aria-hidden className="transition-transform motion-safe:group-hover:translate-x-1" />
            </Link>
            <AutoplayControl autoplay={autoplay} section={proSection} />
          </div>
        </div>
      </Container>
    </section>
  );
}

function Example({ feature, python }: { feature: ProFeature; python: boolean }) {
  const Preview = previews[feature.id];
  return (
    <>
      <div>
        <h3 className="text-balance text-headline-mobile lg:text-[32px] lg:leading-tight">{feature.headline}</h3>
        <p className="mt-3 text-pretty text-muted">{feature.description}</p>
      </div>
      <figure className="min-w-0 text-body-sm text-ink-soft max-md:mt-5">
        <figcaption className="mb-4 flex items-center gap-3 font-mono text-code text-muted">
          <span className="uppercase text-accent-ink">{proSection.preview}</span>
          <span className="h-px flex-1 bg-border-strong" />
          {python && feature.id === "test" ? "test_discounts.py" : feature.caption}
        </figcaption>
        <Preview python={python} />
      </figure>
    </>
  );
}

function Share({ python }: { python: boolean }) {
  return (
    <>
      <div className="mb-2 flex items-center gap-2 font-mono text-label">
        <FolderCodeIcon size={18} aria-hidden /> {python ? "tests/test_cart.py" : "tests/cart.test.ts"}
      </div>
      <p className="font-mono text-[13px] text-danger">Expected 240 · Received 239</p>
      <div className="mt-5 grid gap-2">
        <p className="flex items-center gap-2"><LockIcon size={17} aria-hidden /> Only @maya and @sam</p>
        <p className="flex items-center gap-2"><ClockCircleIcon size={17} aria-hidden /> Expires in 7 days</p>
      </div>
    </>
  );
}

function Review({ python }: { python: boolean }) {
  return (
    <div className="grid gap-3">
      <p>
        <span className="mr-2 font-mono text-accent-ink">@maya</span>
        The discount on a $23.99 book is $2.39. We expected $2.40.
      </p>
      <p>
        <span className="mr-2 font-mono text-accent-ink">@sam</span>
        Found it. <code>{python ? "//" : "Math.floor"}</code> drops the fraction of a cent. We need to round to the nearest cent.
      </p>
    </div>
  );
}

function RegressionTest({ python }: { python: boolean }) {
  if (python) return (
    <pre className="whitespace-pre-wrap font-mono text-[13px] leading-6 [overflow-wrap:anywhere]">
      <code>
        <span className="text-accent-ink">def</span>{' test_rounds_to_cents():\n'}
        {'    cents = discount_for("TEN", 2399)\n'}
        {'    '}<span className="text-accent-ink">assert</span>{' cents == '}<span className="text-success">240</span>
      </code>
    </pre>
  );
  return (
    <pre className="whitespace-pre-wrap font-mono text-[13px] leading-6 [overflow-wrap:anywhere]">
      <code>
        <span className="text-accent-ink">it</span>{'("rounds to cents", () => {\n'}
        {'  const cents =\n    discountFor("TEN", 2399);\n'}
        {'  expect(cents).toBe('}<span className="text-success">240</span>{');\n});'}
      </code>
    </pre>
  );
}

function History() {
  return (
    <div className="flex items-center justify-between gap-4 border-y border-border py-4">
      <div>
        <p className="text-label">Discount rounds down by one cent</p>
        <p className="mt-1 font-mono text-code text-muted">pricing-repro</p>
      </div>
      <span className="inline-flex items-center gap-1 text-success"><CheckIcon size={16} aria-hidden /> Fixed</span>
    </div>
  );
}
