import { Book2Icon, BugIcon, CompassIcon, DownloadMinimalisticIcon, TagPriceIcon } from "@solar-icons/react/linear";

import type { FooterGroup, NavLink } from "@/types/navigation";
import { site } from "./site";

export const headerLinks: (NavLink & { icon: typeof Book2Icon })[] = [
  { title: "Docs", href: "/docs", icon: Book2Icon },
  { title: "Guides", href: "/guides", icon: CompassIcon },
  { title: "Install", href: "/install", icon: DownloadMinimalisticIcon },
  { title: "Case study", href: "/case-study", icon: BugIcon },
  { title: "Pricing", href: "/pricing", icon: TagPriceIcon },
];

export const footerGroups: FooterGroup[] = [
  {
    title: "Product",
    links: [
      { title: "Install", href: "/install" },
      { title: "Pricing", href: "/pricing" },
      { title: "Quick start", href: "/docs/quick-start" },
      { title: "Scan a project", href: "/docs/scan" },
      { title: "Free tools", href: "/#tools" },
      { title: "Options", href: "/docs/options" },
    ],
  },
  {
    title: "Failures",
    links: [
      { title: "TypeScript errors", href: "/docs/typescript-errors" },
      { title: "Runtime errors", href: "/docs/runtime-errors" },
      { title: "Failing tests", href: "/docs/failing-tests" },
      { title: "Build failures", href: "/docs/build-failures" },
    ],
  },
  {
    title: "Learn",
    links: [
      { title: "Docs", href: "/docs" },
      { title: "Guides", href: "/guides" },
      { title: "Make a minimal example", href: "/guides/minimal-reproducible-example" },
      { title: "Case study", href: "/case-study" },
      { title: "How it works", href: "/docs/how-it-works" },
      { title: "AI agents", href: "/docs/ai-agents" },
      { title: "Safety", href: "/docs/safety" },
    ],
  },
  {
    title: "Project",
    links: [
      { title: "GitHub", href: site.repository, external: true },
      { title: "Contributing", href: "/docs/contributing" },
      { title: "Limits", href: "/docs/limits" },
      { title: "Speed", href: "/docs/speed" },
    ],
  },
];
