import { ContentPage } from "@/components/content/content-page";
import { guidesCollection } from "@/lib/collections";
import { metadataFor, staticParams } from "@/lib/content-routes";
import type { SlugProps } from "@/types/content";

export const dynamicParams = false;

export function generateStaticParams() {
  return staticParams(guidesCollection);
}

export async function generateMetadata({ params }: SlugProps) {
  return metadataFor(guidesCollection, (await params).slug);
}

export default async function GuidePage({ params }: SlugProps) {
  return <ContentPage collection={guidesCollection} slug={(await params).slug} />;
}
