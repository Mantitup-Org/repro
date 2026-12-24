"use client";

import { usePathname } from "next/navigation";
import { useEffect } from "react";

/**
 * Repro Pro serves the pricing page, so opening it needs a full page load. This
 * asks the browser to load and draw the page in the background first, so that
 * following the link only has to show it. That starts as soon as the home page
 * opens, and when a link to it is pointed at on other pages.
 *
 * Only list pages that are the same for everyone. Login and account pages must
 * always load fresh. Browsers without speculation rules load the page as usual.
 */
export function Prerender() {
  const eagerness = usePathname() === "/" ? "immediate" : "moderate";

  useEffect(() => {
    const id = `prerender-${eagerness}`;
    // The rule stays when the reader moves on: removing it drops the loaded page.
    if (document.getElementById(id) || !HTMLScriptElement.supports?.("speculationrules")) return;
    const script = document.createElement("script");
    script.id = id;
    script.type = "speculationrules";
    script.textContent = JSON.stringify({ prerender: [{ urls: ["/pricing"], eagerness }] });
    document.head.appendChild(script);
  }, [eagerness]);

  return null;
}
