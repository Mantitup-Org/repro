import type { ComponentType } from "react";

/** One page of docs or guides. Its slug names its MDX file. */
export interface ContentItem {
  slug: string;
  title: string;
  description: string;
  /** A short label shown on cards, such as "Build". */
  tag?: string;
}

export interface ContentGroup {
  title: string;
  items: ContentItem[];
}

/** A collection of MDX pages under one URL, such as `/docs`. */
export interface Collection {
  basePath: string;
  /** The slug of the page that is also shown at `basePath` itself. Search engines get that address. */
  home?: string;
  groups: ContentGroup[];
  load: (slug: string) => Promise<{ default: ComponentType }>;
}

/** The props Next.js passes to a `[slug]` page. */
export interface SlugProps {
  params: Promise<{ slug: string }>;
}
