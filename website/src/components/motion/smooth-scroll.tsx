"use client";

import Lenis from "lenis";
import "lenis/dist/lenis.css";
import { useEffect } from "react";

/** The page's Lenis, while one is running. */
let instance: Lenis | null = null;

/** Scroll to the top of the page, smoothly unless the reader asked for less motion. */
export function scrollToTop() {
  if (instance) {
    instance.scrollTo(0, { duration: 1.2 });
    return;
  }
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  window.scrollTo({ top: 0, behavior: reduce ? "auto" : "smooth" });
}

/**
 * Smooths wheel scrolling on the whole page with Lenis. The page still
 * scrolls natively underneath, so sticky parts, scroll-linked animation and
 * links to #anchors keep working.
 *
 * - Touch scrolling is left to the device.
 * - Boxes that scroll on their own, such as the docs sidebar and code
 *   windows, scroll natively.
 * - Readers who ask for reduced motion get plain scrolling.
 */
export function SmoothScroll() {
  useEffect(() => {
    const lenis = new Lenis({
      autoRaf: true,
      lerp: 0.12,
      allowNestedScroll: true,
      stopInertiaOnNavigate: true,
      respectReducedMotion: true,
    });
    instance = lenis;
    return () => {
      instance = null;
      lenis.destroy();
    };
  }, []);

  return null;
}
