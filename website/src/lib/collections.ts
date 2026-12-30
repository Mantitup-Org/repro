import { docs } from "@/config/docs";
import { guides } from "@/config/guides";
import type { Collection } from "@/types/content";

export const docsCollection: Collection = {
  basePath: "/docs",
  home: "introduction",
  groups: docs,
  load: (slug) => import(`@/content/docs/${slug}.mdx`),
};

export const guidesCollection: Collection = {
  basePath: "/guides",
  groups: guides,
  load: (slug) => import(`@/content/guides/${slug}.mdx`),
};
