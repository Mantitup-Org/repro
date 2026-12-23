"use client";

import { useEffect, useState } from "react";

/**
 * A sidebar link to documentation that only Pro users can read. It asks the
 * Pro app who is signed in, which answers the same way for everyone who is
 * not on a paid plan, so the link stays out of sight for them.
 */
export function ProDocsLink() {
  const [show, setShow] = useState(false);

  useEffect(() => {
    let cancelled = false;
    fetch("/api/g", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ o: "a1" }),
    })
      .then((res) => (res.ok ? res.json() : null))
      .then((data) => {
        if (!cancelled && data?.d?.plan === "pro") setShow(true);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  if (!show) return null;
  return (
    <div>
      <h2 className="mb-2 px-3 font-mono text-code font-normal uppercase text-muted">Pro</h2>
      {/* Another app serves this page, so it needs a full page load. */}
      <a href="/docs/cloud" className="block rounded-md px-3 py-1.5 text-label font-normal text-muted transition-colors hover:text-ink">
        Repro Cloud
      </a>
    </div>
  );
}
