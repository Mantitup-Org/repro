import { site } from "@/config/site";
import type { LinkCopy } from "@/types/copy";

/** The top of the home page. */
export const hero = {
  eyebrow: { label: "Open source", detail: "for JavaScript and TypeScript" },
  title: site.tagline,
  intro: site.description,
  command: "repro scan ./my-app",
  primary: { label: "Get started", href: "/docs/quick-start" } satisfies LinkCopy,
  secondary: { label: "Read the docs", href: "/docs" } satisfies LinkCopy,
};
