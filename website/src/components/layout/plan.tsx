"use client";

import { CheckCircleIcon, CloseIcon, WidgetIcon } from "@solar-icons/react/linear";
import { createContext, useContext, useEffect, useState, type ReactNode } from "react";

/** Reading these from checkout is not leaving it. */
const checkoutPages = ["/payments", "/checkout", "/payment-policy", "/terms", "/privacy"];

type Plan = "free" | "pro" | "former" | null;
const PlanContext = createContext<Plan>(null);

/** One account check for all the wordmarks, including after switching accounts in another tab. */
export function PlanProvider({ children }: { children: ReactNode }) {
  const [notice, setNotice] = useState(false);
  const [plan, setPlan] = useState<Plan>(null);

  useEffect(() => {
    let request: AbortController | undefined;
    let expiry: number | undefined;

    async function refresh() {
      request?.abort();
      clearTimeout(expiry);
      request = new AbortController();
      const { signal } = request;
      try {
        const response = await fetch("/api/g", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ o: "a1" }),
          cache: "no-store",
          signal,
        });
        const result: { d?: { plan?: string; former?: boolean; until?: number | null } } | null = response.ok ? await response.json() : null;
        const account = result?.d;
        if (signal.aborted) return;
        const pro = account?.plan === "pro";
        const current = pro ? "pro" : account?.plan === "free" ? (account.former ? "former" : "free") : null;
        setPlan(current);
        if (pro || !current) setNotice(false);
        // Only a timestamp lives in this tab. Recheck the account before showing a reminder.
        try {
          if (!checkoutPages.includes(location.pathname)) {
            const left = Number(sessionStorage.getItem("repro-checkout"));
            if (left && current && !pro && location.pathname === "/login") {
              location.replace("/pricing");
              return;
            }
            sessionStorage.removeItem("repro-checkout");
            if (current && !pro && left && Date.now() - left < 3_600_000) setNotice(true);
          }
        } catch { /* Storage may be blocked by the browser. */ }
        if (pro && typeof account.until === "number") {
          // Recheck on expiry in case the subscription renewed. Timers cap out near 25 days.
          const remaining = account.until - Date.now();
          const delay = remaining > 0 ? Math.min(2_147_483_647, remaining + 100) : 60_000;
          expiry = window.setTimeout(refresh, delay);
        }
      } catch {
        if (!signal.aborted) { setPlan(null); setNotice(false); }
      }
    }

    function onVisible() {
      if (!document.hidden) void refresh();
    }
    function onRestore(event: PageTransitionEvent) {
      if (event.persisted) void refresh();
    }

    // Let a development remount cancel its redundant initial request.
    const initial = window.setTimeout(refresh, 0);
    document.addEventListener("visibilitychange", onVisible);
    window.addEventListener("pageshow", onRestore);
    return () => {
      clearTimeout(initial);
      request?.abort();
      clearTimeout(expiry);
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("pageshow", onRestore);
    };
  }, []);

  return (
    <PlanContext.Provider value={plan}>
      {children}
      {notice && <CheckoutNotice dismiss={() => setNotice(false)} />}
    </PlanContext.Provider>
  );
}

export function usePro() {
  return useContext(PlanContext) === "pro";
}

export function useDashboard() {
  const plan = useContext(PlanContext);
  return plan === "pro" || plan === "former";
}

export function DashboardLink() {
  if (!useDashboard()) return null;
  return (
    <a data-dashboard-link href="/app" aria-label="Open dashboard" title="Open dashboard"
      className="inline-flex size-10 shrink-0 items-center justify-center rounded-full text-ink-soft transition-colors hover:bg-accent-soft hover:text-accent-ink">
      <WidgetIcon size={19} aria-hidden />
    </a>
  );
}

function CheckoutNotice({ dismiss }: { dismiss: () => void }) {
  return (
    <aside aria-label="Checkout reminder"
      className="animate-notice fixed inset-x-4 bottom-5 z-50 mx-auto flex max-w-[420px] items-start gap-3 rounded-xl border border-border-strong bg-panel p-5 text-ink shadow-[0_8px_36px_#0002] sm:right-6 sm:left-auto">
      <span className="grid size-9 shrink-0 place-items-center rounded-full bg-accent-soft text-accent-ink">
        <CheckCircleIcon size={21} aria-hidden />
      </span>
      <div className="min-w-0">
        <div role="status">
          <p className="text-label-lg">You’re still signed in</p>
          <p className="mt-1 text-body-sm text-muted">We keep your sign-in details for your account and security. We won’t use them for marketing. Choose Get Pro anytime to go straight to checkout while signed in.</p>
        </div>
        <div className="mt-3 flex flex-wrap items-center gap-4">
          <form action="/api/upgrade" method="post">
            <button className="rounded-full bg-accent px-4 py-1.5 text-label text-on-accent hover:bg-accent-hover">Get Pro</button>
          </form>
          <a href="/privacy#account" className="text-label text-muted hover:text-ink">Privacy policy</a>
        </div>
      </div>
      <button aria-label="Dismiss reminder" onClick={dismiss} className="-mt-2 -mr-2 grid size-8 shrink-0 place-items-center rounded-full text-muted hover:bg-surface-strong">
        <CloseIcon size={16} aria-hidden />
      </button>
    </aside>
  );
}

export function ProTag({ large = false }: { large?: boolean }) {
  const pro = usePro();
  if (!pro) return null;
  return (
    <span
      aria-hidden
      className={`pointer-events-none absolute inline-flex items-center rounded-[0.38em] bg-accent px-[0.42em] py-[0.24em] font-mono leading-none font-bold tracking-[0.06em] text-on-accent ${
        large
          ? "top-[16%] -right-[0.4em] text-[max(8px,0.06em)]"
          : "-top-0.5 left-[calc(100%-4px)] text-[9px]"
      }`}
    >
      PRO
    </span>
  );
}
