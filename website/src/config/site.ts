/**
 * Facts about Repro that appear on many pages. Change them here, not in
 * the pages.
 */
export const site = {
  name: "Repro",
  tagline: "Turn a big bug into a tiny reproduction.",
  description:
    "Repro shrinks a JavaScript or TypeScript project to the few lines that still show your bug, checks the result in a clean folder and hands you a folder a maintainer can run in seconds.",
  /** For links in metadata and the sitemap. Set NEXT_PUBLIC_SITE_URL to build for another address. */
  url: process.env.NEXT_PUBLIC_SITE_URL ?? "https://repro.mantitup.tech",
  repository: "https://github.com/Mantitup-Org/repro",
  license: "AGPL-3.0",
  /** The company that makes Repro. */
  maker: { name: "Mantitup", url: "https://mantitup.tech" },
} as const;
