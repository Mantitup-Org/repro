import type { Collection, ContentGroup, ContentItem } from "@/types/content";

export function allItems(collection: Collection): ContentItem[] {
  return collection.groups.flatMap((group) => group.items);
}

export function findItem(collection: Collection, slug: string): ContentItem | undefined {
  return allItems(collection).find((item) => item.slug === slug);
}

export function groupOf(collection: Collection, slug: string): ContentGroup | undefined {
  return collection.groups.find((group) => group.items.some((item) => item.slug === slug));
}

export function hrefFor(collection: Collection, item: ContentItem): string {
  return `${collection.basePath}/${item.slug}`;
}

/** The pages before and after `slug`, in reading order. */
export function neighbours(
  collection: Collection,
  slug: string,
): { previous?: ContentItem; next?: ContentItem } {
  const items = allItems(collection);
  const index = items.findIndex((item) => item.slug === slug);
  return {
    previous: index > 0 ? items[index - 1] : undefined,
    next: index >= 0 && index < items.length - 1 ? items[index + 1] : undefined,
  };
}
