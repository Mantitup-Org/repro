import type { Metadata } from "next";

import { site } from "@/config/site";
import { datesOf } from "./history";
import { pageAt, previewImage, type PublicPage } from "./pages";

const absolute = (path: string) => new URL(path, site.url).toString();

/** The title, description, canonical address and link preview of a page. */
export function metadataOf(path: string, type: "website" | "article" = "website"): Metadata {
  const page = pageAt(path);
  const home = path === "/";
  const title = home ? page.title : `${page.title} · ${site.name}`;
  const image = {
    url: previewImage(page),
    width: 1200,
    height: 630,
    type: "image/png",
    alt: home ? `repro. ${site.tagline} Open source for JavaScript, TypeScript and Python.` : title,
  };
  const dates = type === "article" ? datesOf(page.sources) : undefined;
  return {
    title: { absolute: title },
    description: page.description,
    alternates: { canonical: path },
    // Next.js replaces these objects as a whole, so each page gives all of them.
    openGraph: {
      siteName: site.name,
      title,
      description: page.description,
      url: path,
      images: [image],
      ...(type === "article"
        ? { type, publishedTime: dates?.created, modifiedTime: dates?.modified }
        : { type }),
    },
    twitter: { card: "summary_large_image", title, description: page.description, images: [image] },
  };
}

const softwareId = absolute("/#software");
const npmPackage = "https://www.npmjs.com/package/@mantitup/repro";

const organization = {
  "@type": "Organization",
  "@id": absolute("/#organization"),
  name: "Mantitup",
  url: "https://mantitup.tech",
  sameAs: [new URL(".", site.repository).toString().replace(/\/$/, "")],
};
const website = {
  "@type": "WebSite",
  "@id": absolute("/#website"),
  name: site.name,
  url: absolute("/"),
  inLanguage: "en",
  publisher: { "@id": organization["@id"] },
};

/** Facts about the program, for the home page. No ratings: there are none to report. */
export const homeData = () => [
  organization,
  website,
  {
    "@type": "SoftwareApplication",
    "@id": softwareId,
    name: site.name,
    alternateName: "Repro by Mantitup",
    identifier: "@mantitup/repro",
    description: pageAt("/").description,
    url: absolute("/"),
    image: absolute("/repro-share-light.png"),
    applicationCategory: "DeveloperApplication",
    operatingSystem: "Windows, macOS, Linux",
    softwareRequirements: "Node.js 18 or later",
    downloadUrl: npmPackage,
    installUrl: absolute("/install"),
    softwareHelp: absolute("/docs"),
    license: "https://www.gnu.org/licenses/agpl-3.0.html",
    isAccessibleForFree: true,
    // The command-line program. Repro Pro is a separate subscription.
    offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
    publisher: { "@id": organization["@id"] },
    sameAs: [site.repository, npmPackage],
  },
];

/** Where a page sits, from the home page down. */
export function breadcrumbs(...trail: { name: string; path: string }[]) {
  return {
    "@type": "BreadcrumbList",
    itemListElement: [{ name: site.name, path: "/" }, ...trail].map(({ name, path }, index) => ({
      "@type": "ListItem",
      position: index + 1,
      name,
      item: absolute(path),
    })),
  };
}

export function articleData(page: PublicPage, heading: string) {
  const dates = datesOf(page.sources);
  return {
    "@type": "TechArticle",
    about: { "@id": softwareId },
    "@id": absolute(`${page.path}#article`),
    headline: heading,
    alternativeHeadline: page.title === heading ? undefined : page.title,
    description: page.description,
    url: absolute(page.path),
    mainEntityOfPage: absolute(page.path),
    image: absolute(previewImage(page)),
    datePublished: dates?.created,
    dateModified: dates?.modified,
    inLanguage: "en",
    author: { "@type": "Organization", name: "The Repro contributors", url: site.repository },
    publisher: organization,
    isPartOf: { "@type": "WebSite", "@id": website["@id"], name: site.name, url: website.url },
  };
}
