"use client";

import { ArrowUpIcon } from "@solar-icons/react/linear";

import { footer } from "@/data/layout";
import { Button } from "@/components/ui/button";
import { scrollToTop } from "@/components/motion/smooth-scroll";

/** Scrolls back to the top. From the keyboard it also moves focus to the start of the page. */
export function BackToTop({ className }: { className?: string }) {
  return (
    <Button
      type="button"
      variant="ghost"
      size="sm"
      className={className}
      trailingIcon={<ArrowUpIcon size={14} aria-hidden />}
      onClick={(event) => {
        scrollToTop();
        // A click from the keyboard has no pointer, so its detail is 0.
        if (event.detail === 0) document.querySelector<HTMLElement>("header a")?.focus({ preventScroll: true });
      }}
    >
      {footer.backToTop}
    </Button>
  );
}
