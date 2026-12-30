import type { MetadataRoute } from "next";

import { site } from "@/config/site";
import { datesOf } from "@/lib/history";
import { publicPages } from "@/lib/pages";

/** Written once at build time, as the static export requires. */
export const dynamic = "force-static";

export default function sitemap(): MetadataRoute.Sitemap {
  const url = (path: string) => new URL(path, site.url).toString();
  return [
    ...publicPages.map(({ path, sources }) => ({ url: url(path), lastModified: datesOf(sources)?.modified })),
    // The Pro app serves these on the same domain.
    ...["/privacy", "/terms", "/payment-policy"].map((path) => ({ url: url(path) })),
  ];
}
