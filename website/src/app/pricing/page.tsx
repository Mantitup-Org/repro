import type { Metadata } from "next";

import { LongPageSketches } from "@/components/illustrations/background";
import { Pricing } from "@/components/pricing/pricing";
import { pricingMeta } from "@/data/pricing";

export const metadata: Metadata = {
  ...pricingMeta,
  alternates: { canonical: "/pricing" },
};

export default function PricingPage() {
  return (
    <>
      <Pricing />
      {/* They start below the hero, which has drawings of its own. */}
      <LongPageSketches className="top-80" />
    </>
  );
}
