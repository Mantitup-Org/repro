/**
 * Only what the pricing page needs before its content arrives, or when it does
 * not. The content itself comes from the Pro app: see `@/lib/pricing`.
 */
export const pricingMeta = {
  title: "Pricing",
  description: "Compare the free, open-source Repro CLI with Repro Pro.",
};

export const pricingStatus = {
  loading: "Loading pricing",
  failedTitle: "Pricing didn’t load",
  failedBody: "Check your connection and try again.",
  retry: "Try again",
};
