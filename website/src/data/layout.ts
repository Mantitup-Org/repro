import { site } from "@/config/site";
import type { LinkCopy } from "@/types/copy";

/** Text in the header, on every page. Its links are in `@/config/navigation`. */
export const header = {
  logoLabel: `${site.name} home`,
  wordmark: "repro",
  mainNavLabel: "Main",
  mobileNavLabel: "Mobile",
  menuLabel: "Menu",
  github: { label: "GitHub", href: site.repository } satisfies LinkCopy,
  start: { label: "Get started", href: "/docs/quick-start" } satisfies LinkCopy,
};

/** Text in the footer, on every page. Its link groups are in `@/config/navigation`. */
export const footer = {
  title: site.tagline,
  note: "Nothing is uploaded. Reproductions stay on your computer until you choose to share them.",
  start: { label: "Get started", href: "/docs/quick-start" } satisfies LinkCopy,
  github: { label: "View on GitHub", href: site.repository } satisfies LinkCopy,
  wordmark: "repro",
  copyright: "© {year} {name} contributors · {license}",
  /** Follows the copyright. {maker} becomes a link to the maker's site. */
  madeBy: "A {maker} product",
  backToTop: "Back to top",
};

/** The first link on every page, for keyboard users. */
export const skipLink = "Skip to content";
