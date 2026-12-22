import type { ReactNode } from "react";

import { ContentShell } from "@/components/content/content-shell";
import { guidesCollection } from "@/lib/collections";
import { contentLabels } from "@/data/ui";

export default function GuideLayout({ children }: { children: ReactNode }) {
  return (
    <ContentShell collection={guidesCollection} label={contentLabels.guides}>
      {children}
    </ContentShell>
  );
}
