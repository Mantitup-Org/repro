import type { ReactNode } from "react";

import { ContentShell } from "@/components/content/content-shell";
import { docsCollection } from "@/lib/collections";
import { contentLabels } from "@/data/ui";

export default function DocsLayout({ children }: { children: ReactNode }) {
  return (
    <ContentShell collection={docsCollection} label={contentLabels.docs}>
      {children}
    </ContentShell>
  );
}
