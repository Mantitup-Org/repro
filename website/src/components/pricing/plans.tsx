import { useEffect, useState } from "react";
import { ArrowDownIcon, CheckIcon, InfoCircleIcon } from "@solar-icons/react/linear";

import { PlanSketch } from "@/components/illustrations/pricing";
import { usePro } from "@/components/layout/plan";
import { Button, buttonClasses, ButtonLink } from "@/components/ui/button";
import { Container } from "@/components/ui/container";
import { refreshPricing } from "@/lib/pricing";
import type { Plan } from "@/types/pricing";
import { compareId } from "./comparison";

function ProPrice({ plan }: { plan: Extract<Plan, { id: "pro" }> }) {
  const [inr, selectInr] = useState(false);
  const [loading, setLoading] = useState(false);
  useEffect(() => {
    let active = true;
    const refresh = async () => {
      if (document.hidden) return;
      await refreshPricing(inr);
      if (active) setLoading(false);
    };
    if (inr) void refresh();
    const timer = window.setInterval(refresh, 60_000);
    document.addEventListener("visibilitychange", refresh);
    return () => {
      active = false;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", refresh);
    };
  }, [inr]);

  const estimate = plan.open && inr && plan.inrEstimate;
  const waiting = plan.open && inr && !estimate;
  const pending = waiting && loading;
  const unavailable = waiting && !loading;
  const note = estimate ? `India estimate for ${plan.status}. Final amount at checkout.`
    : pending ? "Checking the INR price…" : unavailable ? "INR estimate unavailable. Showing USD." : "";
  const label = estimate ? `≈ ${estimate} / month` : plan.status;
  return (
    <div className="max-w-[72%]">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="text-headline-mobile">{plan.name}</h2>
        {plan.open && (
          <div role="group" aria-label="Display currency" className="inline-flex rounded-full border border-border-strong p-0.5">
            {["USD", "INR"].map((code) => (
              <button
                key={code}
                type="button"
                aria-pressed={inr === (code === "INR")}
                className="rounded-full px-3 py-1 text-label text-muted hover:text-ink aria-pressed:bg-ink aria-pressed:text-panel"
                onClick={() => {
                  const next = code === "INR";
                  if (next === inr) return;
                  setLoading(next);
                  selectInr(next);
                }}
              >{code}</button>
            ))}
          </div>
        )}
      </div>
      <div className="@container mt-3 short:mt-2">
        <p
          aria-live="polite"
          aria-atomic="true"
          title={note || undefined}
          className="flex min-h-12 items-center gap-2 font-display text-[clamp(1rem,10cqi,2rem)] leading-tight font-semibold tracking-tight tabular-nums [overflow-wrap:anywhere]"
        >
          <span className={label.length > 18 ? "text-[clamp(1rem,7cqi,1.5rem)]" : undefined}>{label}</span>
          {pending && <span aria-hidden className="size-3.5 shrink-0 rounded-full border-2 border-border-strong border-t-ink motion-safe:animate-spin" />}
          {unavailable && <InfoCircleIcon aria-hidden size={18} className="shrink-0 text-warning-ink" />}
          {note && <span className="sr-only">{note}</span>}
        </p>
      </div>
    </div>
  );
}

function PlanCard({ plan }: { plan: Plan }) {
  const subscribed = usePro();
  const pro = plan.id === "pro";
  return (
    <article className="flex h-full flex-col overflow-hidden md:row-span-3 md:grid md:grid-rows-subgrid md:gap-0 rounded-xl border border-border bg-panel dark:bg-linear-to-b dark:from-surface dark:to-panel dark:to-50%">
      <div className="relative flex flex-col justify-center px-5 py-6 sm:px-7 lg:px-9 short:py-4">
        {pro ? (
          <ProPrice plan={plan} />
        ) : (
          // Match the Pro heading line, gap and price row at the current card scale.
          <h2 className="flex items-center text-headline-mobile md:h-[calc(1.3*var(--text-headline-mobile)+17*var(--spacing))] md:text-[clamp(3.75rem,7vw,4.5*var(--card-unit))] md:tracking-[-0.035em] short:h-[calc(1.3*var(--text-headline-mobile)+14*var(--spacing))] short:text-[length:calc(4*var(--card-unit))]">{plan.name}</h2>
        )}
        <PlanSketch plan={plan.id} />
      </div>
      <div aria-hidden className="relative mx-5 border-t border-dashed border-border-strong sm:mx-7 lg:mx-9">
        <span className="absolute -left-5 top-0 size-5 -translate-x-1/2 -translate-y-1/2 rounded-full border border-border bg-canvas sm:-left-7 lg:-left-9" />
        <span className="absolute -right-5 top-0 size-5 translate-x-1/2 -translate-y-1/2 rounded-full border border-border bg-canvas sm:-right-7 lg:-right-9" />
      </div>
      <div className="flex flex-1 flex-col px-5 py-6 sm:px-7 lg:px-9 short:py-5">
        <p className="text-label-lg">{plan.summary}</p>
        <ul className="mb-6 mt-4 flex-1 space-y-3 text-body-sm text-ink-soft lg:text-body short:mb-5 short:mt-3 short:space-y-2">
          {plan.highlights.map((item) => (
            <li key={item} className="flex gap-2.5">
              <CheckIcon size={17} className="mt-0.5 flex-none rounded-full bg-accent p-0.5 text-on-accent lg:mt-1" aria-hidden />
              {item}
            </li>
          ))}
        </ul>
        <div data-hero-cta={pro ? undefined : ""}>
          {pro ? (
            subscribed ? (
              <a href="/app" className={buttonClasses("primary", "md", "w-full")}>Open dashboard</a>
            ) : !plan.open ? (
              <Button type="button" disabled variant="secondary" className="w-full cursor-not-allowed text-muted disabled:border-border-strong">
                {plan.status}
              </Button>
            ) : (
              <form method="post" action="/api/upgrade">
                <button className={buttonClasses("primary", "md", "w-full")}>Get Pro</button>
              </form>
            )
          ) : (
            <ButtonLink href={plan.cta.href} className="w-full">{plan.cta.label}</ButtonLink>
          )}
        </div>
      </div>
    </article>
  );
}

export function Plans({ plans, compareLabel }: { plans: Plan[]; compareLabel: string }) {
  return (
    <Container>
      <div className="card-scale mx-auto grid max-w-[480px] gap-5 md:max-w-[calc(60*var(--card-unit))] md:grid-cols-2 md:gap-y-0 lg:gap-x-6">
        {plans.map((plan) => (
          <PlanCard key={plan.id} plan={plan} />
        ))}
      </div>
      <form method="post" action="/api/upgrade?for=teams" className="mt-6 text-center text-body-sm text-muted">
        Invited to a team? <button className="text-label text-ink underline decoration-accent underline-offset-4">Open invitations</button>
      </form>
      <div className="mt-2 text-center">
        <a
          href={`#${compareId}`}
          className="group inline-flex min-h-11 items-center gap-2 text-label text-ink-soft transition-colors hover:text-accent-ink"
        >
          {compareLabel}
          <ArrowDownIcon size={16} aria-hidden className="transition-transform motion-safe:group-hover:translate-y-0.5" />
        </a>
      </div>
    </Container>
  );
}
