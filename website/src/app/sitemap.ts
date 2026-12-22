import type { MetadataRoute } from "next";

import { site } from "@/config/site";
import { allItems, hrefFor } from "@/lib/content";
import { docsCollection, guidesCollection } from "@/lib/collections";

export default function sitemap(): MetadataRoute.Sitemap {
  const pages = ["/", "/install", "/docs", "/guides"];
  for (const collection of [docsCollection, guidesCollection]) {
    for (const item of allItems(collection)) pages.push(hrefFor(collection, item));
  }
  return pages.map((path) => ({ url: new URL(path, site.url).toString() }));
}
