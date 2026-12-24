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
let request: Promise<void> | undefined;
const listeners = new Set<() => void>();

function set(next: PricingState) {
  state = next;
  listeners.forEach((listener) => listener());
}

/** Fetch the content once. Later calls reuse the answer, unless it failed. */
export function loadPricing() {
  if (state.status === "failed") set(loading);
  request ??= fetch(endpoint)
    .then((res) => {
      if (!res.ok) throw new Error(`${endpoint} answered ${res.status}`);
      return res.json();
    })
    .then((content: PricingContent) => set({ status: "ready", content }))
    .catch(() => {
      request = undefined;
      set({ status: "failed" });
    });
  return request;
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
