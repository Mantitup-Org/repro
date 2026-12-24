"use client";

import type { ReactNode } from "react";
import { buttonClasses } from "@/components/ui/button";
import { useDashboard } from "./plan";

export function SessionAction({ children, mobile = false }: { children: ReactNode; mobile?: boolean }) {
  const dashboard = useDashboard();
  if (!dashboard) return children;
  const classes = mobile ? "mt-2 h-11 w-full" : "ml-2 max-lg:px-3 max-lg:text-label lg:ml-3";
  return <a href="/app" className={buttonClasses("primary", "md", classes)}>Dashboard</a>;
}
