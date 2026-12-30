/**
 * Facts about Repro that appear on many pages. Change them here, not in
 * the pages.
 */
export const site = {
  name: "Repro",
  tagline: "Turn a big bug into a tiny reproduction.",
  description:
    "Repro by Mantitup is an open-source CLI that shrinks a failing JavaScript, TypeScript or Python project and checks the result twice in a clean folder.",
  /** For links in metadata and the sitemap. Set NEXT_PUBLIC_SITE_URL to build for another address. */
  url: process.env.NEXT_PUBLIC_SITE_URL ?? "https://repro.mantitup.tech",
  repository: "https://github.com/Mantitup-Org/repro",
  license: "AGPL-3.0",
} as const;
