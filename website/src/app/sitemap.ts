import type { MetadataRoute } from "next";

import { site } from "@/config/site";
import { allItems, hrefFor } from "@/lib/content";
import { docsCollection, guidesCollection } from "@/lib/collections";

/** Written once at build time, as the static export requires. */
export const dynamic = "force-static";

export default function sitemap(): MetadataRoute.Sitemap {
  const pages = ["/", "/install", "/pricing", "/privacy", "/terms", "/payment-policy", "/docs", "/guides", "/case-study", "/case-study/paper"];
  for (const collection of [docsCollection, guidesCollection]) {
    for (const item of allItems(collection)) pages.push(hrefFor(collection, item));
  }
  return pages.map((path) => ({ url: new URL(path, site.url).toString() }));
}
