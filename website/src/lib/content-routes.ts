import type { Metadata } from "next";

import type { Collection } from "@/types/content";
import { allItems, findItem } from "./content";

/** Every slug of a collection, for `generateStaticParams`. */
export function staticParams(collection: Collection) {
  return allItems(collection).map((item) => ({ slug: item.slug }));
}

export function metadataFor(collection: Collection, slug: string): Metadata {
  const item = findItem(collection, slug);
  if (!item) return {};
  return {
    title: item.title,
    description: item.description,
    alternates: { canonical: `${collection.basePath}/${slug}` },
  };
}
