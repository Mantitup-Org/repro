"use client";

import type { ReactNode } from "react";
import { useEffect, useRef, useState } from "react";

/** How far to scroll before the header hides on pages with no hero. */
const fallbackOffset = 320;
/** Scroll this many pixels the same way before the header reacts, to ignore jitter. */
const tolerance = 6;
/** Within this many pixels of the top, the header is transparent and page-wide. */
const topZone = 8;

/**
 * The sticky header. At the top of the page it is transparent and as wide as
 * the page; once the reader scrolls it becomes a narrower floating bar. Once
 * the hero's own buttons (`data-hero-cta`) have scrolled up past it,
 * `data-past-hero` lets the header show its Get started button. After the hero it slides away on the
 * way down and comes back on the way up. It stays put while the mobile menu
 * is open or something inside it has focus.
 */
export function HeaderFrame({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLElement>(null);
  const [hidden, setHidden] = useState(false);
  // The page loads at the top, so the server renders the transparent header.
  const [atTop, setAtTop] = useState(true);
  const [pastHeroCta, setPastHeroCta] = useState(false);

  useEffect(() => {
    const menu = ref.current?.querySelector("details");
    if (!menu) return;

    const desktop = window.matchMedia("(min-width: 48rem)");
    const close = () => {
      menu.open = false;
    };
    const dismiss = (event: Event) => {
      if (!menu.open || !(event.target instanceof Element)) return;
      if (!menu.contains(event.target) || (event.type === "click" && event.target.closest("a"))) {
        close();
      }
    };
    const escape = (event: KeyboardEvent) => {
      if (menu.open && event.key === "Escape") {
        close();
        menu.querySelector("summary")?.focus();
      }
    };

    desktop.addEventListener("change", close);
    document.addEventListener("click", dismiss);
    document.addEventListener("focusin", dismiss);
    document.addEventListener("keydown", escape);
    return () => {
      desktop.removeEventListener("change", close);
      document.removeEventListener("click", dismiss);
      document.removeEventListener("focusin", dismiss);
      document.removeEventListener("keydown", escape);
    };
  }, []);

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
      setAtTop(y <= topZone);
      const header = ref.current;

      // The hero's buttons, or the whole hero if they are not marked.
      const cta = document.querySelector("[data-hero-cta]") ?? document.querySelector("[data-hero]");
      if (cta && header) {
        setPastHeroCta(cta.getBoundingClientRect().bottom < header.getBoundingClientRect().bottom);
      }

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

    // A reload can open the page part way down.
    update();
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
      data-site-header
      data-hidden={hidden || undefined}
      data-top={atTop || undefined}
      data-past-hero={pastHeroCta || undefined}
      onFocus={() => setHidden(false)}
      className="group sticky top-0 z-40 px-3 pt-3 transition-transform duration-300 ease-out will-change-transform data-hidden:-translate-y-[calc(100%+0.5rem)] motion-reduce:transition-none sm:px-5"
    >
      {children}
    </header>
  );
}
