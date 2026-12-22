import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

/** Centers content at the page width. */
export function Container({ children, className }: { children: ReactNode; className?: string }) {
  return <div className={cn("mx-auto w-full max-w-page px-5 sm:px-8", className)}>{children}</div>;
}
