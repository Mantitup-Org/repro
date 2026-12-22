/**
 * Facts about Repro that appear on many pages. Change them here, not in
 * the pages.
 */
export const site = {
  name: "Repro",
  tagline: "Turn a big bug into a tiny reproduction.",
  description:
    "Repro shrinks a JavaScript or TypeScript project to the few lines that still show your bug, checks the result in a clean folder and hands you a folder a maintainer can run in seconds.",
  /** Set NEXT_PUBLIC_SITE_URL when you deploy, for links in metadata. */
  url: process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3000",
  repository: "https://github.com/Mantitup-Org/repro",
  license: "MIT or Apache-2.0",
} as const;
