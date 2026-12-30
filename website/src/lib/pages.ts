import { site } from "@/config/site";
import { search } from "@/config/search";
import { installPage, guidesPage } from "@/data/pages";
import { caseStudyPage } from "@/data/case-study";
import { paper } from "@/data/paper";
import { pricingMeta } from "@/data/pricing";
import type { Collection } from "@/types/content";
import { docsCollection, guidesCollection } from "./collections";
import { allItems, canonicalFor } from "./content";

/** A page of this site that search engines should list. */
export interface PublicPage {
  path: string;
  /** For search results and link previews. The heading on the page can be shorter. */
  title: string;
  description: string;
  section: string;
  /** The files that hold its text, for the date it last changed. */
  sources: string[];
}

function page(path: string, section: string, sources: string[], fallback: { title: string; description: string }): PublicPage {
  const { title, description } = search[path] ?? fallback;
  return { path, section, sources, title, description };
}

const pagesOf = (collection: Collection, section: string) =>
  allItems(collection).map((item) =>
    page(canonicalFor(collection, item), section, [`src/content${collection.basePath}/${item.slug}.mdx`], item));

/** Every page that this repository serves, once. The sitemap, link previews and llms.txt follow it. */
export const publicPages: PublicPage[] = [
  page("/", site.name, ["src/app/page.tsx", "src/components/home/", "src/data/hero.ts", "src/config/site.ts"], { title: site.name, description: site.description }),
  page("/install", "Install", ["src/data/install.ts", "src/data/pages.ts", "src/components/install/"], installPage.meta),
  page("/pricing", "Pricing", ["src/data/pricing.ts", "src/components/pricing/"], pricingMeta),
  ...pagesOf(docsCollection, "Docs"),
  page("/guides", "Guides", ["src/config/guides.ts", "src/data/pages.ts"], guidesPage.meta),
  ...pagesOf(guidesCollection, "Guide"),
  page("/case-study", "Case study", ["src/data/case-study.ts", "src/data/examples.ts"], caseStudyPage.meta),
  page(paper.href, "Technical report", ["src/content/paper.mdx", "src/data/paper.ts"], paper.meta),
];

export function pageAt(path: string): PublicPage {
  const found = publicPages.find((entry) => entry.path === path);
  if (!found) throw new Error(`${path} is not in publicPages`);
  return found;
}

/** The link preview of a page. The home page has a drawn one. */
export const previewImage = ({ path }: PublicPage) =>
  path === "/" ? "/repro-share-light.png" : `/og/${path.slice(1).replaceAll("/", "-")}.png`;
