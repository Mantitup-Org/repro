import { ContentPage } from "@/components/content/content-page";
import { docsCollection } from "@/lib/collections";
import { metadataFor, staticParams } from "@/lib/content-routes";
import type { SlugProps } from "@/types/content";

export const dynamicParams = false;

export function generateStaticParams() {
  return staticParams(docsCollection);
}

export async function generateMetadata({ params }: SlugProps) {
  return metadataFor(docsCollection, (await params).slug);
}

export default async function DocPage({ params }: SlugProps) {
  return <ContentPage collection={docsCollection} slug={(await params).slug} />;
}
