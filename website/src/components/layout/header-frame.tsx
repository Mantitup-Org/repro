"use client";

import type { ReactNode } from "react";
import { useEffect, useRef, useState } from "react";

/** How far to scroll before the header hides on pages with no hero. */
const fallbackOffset = 320;
/** Scroll this many pixels the same way before the header reacts, to ignore jitter. */
const tolerance = 6;

/**
 * The sticky header. Once the reader scrolls down past the hero it slides
 * away, and it comes back as soon as they scroll up. It stays put while the
 * mobile menu is open or something inside it has focus.
 */
export function HeaderFrame({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLElement>(null);
  const [hidden, setHidden] = useState(false);

  useEffect(() => {
    let lastY = window.scrollY;
    let frame = 0;

    function heroBottom() {
      const hero = document.querySelector("[data-hero]");
      if (!hero) return fallbackOffset;
      return hero.getBoundingClientRect().bottom + window.scrollY;
    }

    function update() {
      frame = 0;
      const y = window.scrollY;
      const header = ref.current;
      const held = !!header && (header.matches(":focus-within") || !!header.querySelector("details[open]"));

      if (held || y <= heroBottom()) {
        setHidden(false);
        lastY = y;
        return;
      }
      if (y > lastY + tolerance) {
        setHidden(true);
        lastY = y;
      } else if (y < lastY - tolerance) {
        setHidden(false);
        lastY = y;
      }
    }

    function onScroll() {
      if (!frame) frame = requestAnimationFrame(update);
    }

    window.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", onScroll);
      if (frame) cancelAnimationFrame(frame);
    };
  }, []);

  // Other sticky parts of the page, such as the docs sidebar, move up with it.
  useEffect(() => {
    document.documentElement.toggleAttribute("data-header-hidden", hidden);
  }, [hidden]);

  return (
    <header
      ref={ref}
      data-hidden={hidden || undefined}
      onFocus={() => setHidden(false)}
      className="sticky top-0 z-40 px-3 pt-3 transition-transform duration-300 ease-out will-change-transform data-hidden:-translate-y-[calc(100%+0.5rem)] motion-reduce:transition-none sm:px-5"
    >
      {children}
    </header>
  );
}
