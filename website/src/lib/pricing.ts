import { useEffect, useSyncExternalStore } from "react";

import type { PricingContent } from "@/types/pricing";

/** Served by the Pro app, which shares this site's domain. */
const endpoint = "/api/pricing";

export type PricingState =
  | { status: "loading" }
  | { status: "failed" }
  | { status: "ready"; content: PricingContent };

const loading: PricingState = { status: "loading" };

// Kept outside React, so the answer survives moving between pages.
let state: PricingState = loading;
let request: { inr: boolean; pending: Promise<void> } | undefined;
let fetchedAt = 0;
const listeners = new Set<() => void>();

function set(next: PricingState) {
  state = next;
  listeners.forEach((listener) => listener());
}

/** Preload USD only. A background refresh must not leave an expired conversion on screen. */
export function loadPricing() {
  if (request || (state.status === "ready" && Date.now() - fetchedAt < 60_000)) return;
  return refreshPricing(false);
}

export function refreshPricing(inr: boolean) {
  if (request?.inr === inr) return request.pending;
  if (state.status === "failed") set(loading);
  const url = inr ? endpoint + "?currency=INR" : endpoint;
  const pending = fetch(url, { cache: "no-store", signal: AbortSignal.timeout(15_000) })
    .then((res) => {
      if (!res.ok) throw new Error(`${endpoint} answered ${res.status}`);
      return res.json();
    })
    .then((content: PricingContent) => {
      if (request?.pending !== pending) return;
      fetchedAt = Date.now();
      set({ status: "ready", content });
    })
    .catch(() => {
      if (request?.pending !== pending) return;
      if (state.status !== "ready") return set({ status: "failed" });
      const plans = state.content.plans.map((plan) =>
        plan.id === "pro" ? { ...plan, inrEstimate: null } : plan);
      set({ status: "ready", content: { ...state.content, plans } });
    })
    .finally(() => {
      if (request?.pending === pending) request = undefined;
    });
  request = { inr, pending };
  return pending;
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** The pricing content, ready on the first render if it was already fetched. */
export function usePricing(): PricingState {
  useEffect(() => {
    loadPricing();
  }, []);
  // The page is built ahead of time without the content, so it starts as loading.
  return useSyncExternalStore(subscribe, () => state, () => loading);
}
