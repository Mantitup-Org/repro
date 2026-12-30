/**
 * Only what the pricing page needs before its content arrives, or when it does
 * not. The content itself comes from the Pro app: see `@/lib/pricing`.
 */
export const pricingMeta = {
  title: "Pricing",
  description: "Compare the free, open-source Repro CLI with Repro Pro.",
};

export const pricingStatus = {
  heading: "Repro pricing",
  loading: "Loading pricing",
  withoutScripts:
    "The Repro command-line tool is free and open source. Repro Pro adds private sharing, a shared bug history for your team, regression tests and priority support. Turn on JavaScript to see the current price.",
  failedTitle: "Pricing didn’t load",
  failedBody: "Check your connection and try again.",
  retry: "Try again",
};
