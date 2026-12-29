import type { LinkCopy, SectionCopy } from "./copy";

/**
 * What `/api/pricing` returns. The Pro app owns the words, prices and features
 * on the pricing page; this repository only draws them. Keep this file in step
 * with `src/types/pricing.ts` there.
 */
export interface PricingContent {
  page: SectionCopy & { compareLabel: string };
  plans: Plan[];
  compare: CompareCopy;
  groups: FeatureGroup[];
  closing: { title: string; body: string };
}

export type Plan = {
  name: string;
  summary: string;
  highlights: string[];
} & (
  | { id: "free"; price: string; per: string; cta: LinkCopy }
  /** `open`: people can pay for it now. Otherwise the button only shows `status`. */
  | { id: "pro"; status: string; open?: boolean; inrEstimate?: string | null }
);

/** The words around the comparison table. */
export interface CompareCopy {
  eyebrow: string;
  title: string;
  differences: string;
  columns: { feature: string; free: string; pro: string };
  included: string;
  notIncluded: string;
  soon: string;
}

export interface FeatureGroup {
  title: string;
  /** None of the rows are built yet. */
  soon?: boolean;
  /** `soon`: planned for Pro, but not built yet. */
  rows: { name: string; free: boolean; pro: boolean; soon?: boolean }[];
}
