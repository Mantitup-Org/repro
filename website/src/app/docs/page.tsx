import type { Metadata } from "next";

import { ContentPage } from "@/components/content/content-page";
import { allItems } from "@/lib/content";
import { docsCollection } from "@/lib/collections";
import { metadataFor } from "@/lib/content-routes";

// /docs shows the first page of the docs.
const first = allItems(docsCollection)[0].slug;

export const metadata: Metadata = { ...metadataFor(docsCollection, first), alternates: { canonical: "/docs" } };

export default function DocsHome() {
  return <ContentPage collection={docsCollection} slug={first} />;
}
