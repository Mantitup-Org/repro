import type { Metadata } from "next";

import { LongPageSketches } from "@/components/illustrations/background";
import { Pricing } from "@/components/pricing/pricing";
import { metadataOf } from "@/lib/seo";

export const metadata: Metadata = metadataOf("/pricing");

export default function PricingPage() {
  return (
    <>
      <Pricing />
      {/* They start below the hero, which has drawings of its own. */}
      <LongPageSketches className="top-80" />
    </>
  );
}
