"use client";

import { useEffect } from "react";

import { loadPricing } from "@/lib/pricing";

/** Fetches the pricing content in the background, so that its page opens at once. */
export function PricingPreload() {
  useEffect(() => {
    // Let the page the reader asked for finish first. Safari has no idle callback.
    if (!window.requestIdleCallback) {
      const timer = setTimeout(loadPricing, 500);
      return () => clearTimeout(timer);
    }
    const idle = requestIdleCallback(() => loadPricing(), { timeout: 2000 });
    return () => cancelIdleCallback(idle);
  }, []);

  return null;
}
