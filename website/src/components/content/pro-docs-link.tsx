"use client";

import { usePro } from "@/components/layout/plan";

export function ProDocsLink() {
  const show = usePro();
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
