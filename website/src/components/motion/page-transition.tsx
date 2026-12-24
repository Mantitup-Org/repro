import { ViewTransition, type ReactNode } from "react";

/**
 * Fades the old page out and the new one in when a link is followed. It belongs
 * in a `template.tsx`, which Next.js replaces on navigation; a layout stays, so
 * it would never animate. The first page a reader opens shows at once.
 * The animation is in globals.css.
 */
export function PageTransition({ children }: { children: ReactNode }) {
  return (
    <ViewTransition enter="page" exit="page" default="none">
      {/* One box, so a page of several sections moves as one. */}
      <div>{children}</div>
    </ViewTransition>
  );
}
