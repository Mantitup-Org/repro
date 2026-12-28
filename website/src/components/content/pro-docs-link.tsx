import { ArrowRightIcon } from "@solar-icons/react/linear";
import Link from "next/link";

export function ProDocsLink({ slug, title }: { slug: string; title: string }) {
  return (
    <Link href={`/docs/${slug}`} aria-label={`Read the ${title} guide`} className="group mt-3 inline-flex min-h-11 items-center gap-2 text-label hover:text-accent-ink">
      Read the guide
      <ArrowRightIcon size={16} aria-hidden className="transition-transform motion-safe:group-hover:translate-x-1" />
    </Link>
  );
}
