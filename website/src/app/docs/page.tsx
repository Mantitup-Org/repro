import type { Metadata } from "next";

import { ContentPage } from "@/components/content/content-page";
import { docsCollection } from "@/lib/collections";
import { metadataOf } from "@/lib/seo";

export const metadata: Metadata = metadataOf("/docs", "article");

export default function DocsHome() {
  return <ContentPage collection={docsCollection} slug={docsCollection.home!} />;
}
