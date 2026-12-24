import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

/** A small technical label above a title, in uppercase monospace. */
export function Eyebrow({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <p className={cn("font-mono text-code uppercase text-muted dark:text-accent-ink dark:sm:tracking-[0.08em]", className)}>
      {children}
    </p>
  );
}

/** The label, title and introduction at the top of a home page section, centred. */
export function SectionIntro({
  eyebrow,
  title,
  children,
  id,
  className,
}: {
  eyebrow: string;
  title: string;
  children?: ReactNode;
  /** For the section's aria-labelledby. */
  id?: string;
  className?: string;
}) {
  return (
    <div className={cn("mx-auto flex max-w-3xl flex-col items-center text-center", className)}>
      <Eyebrow>{eyebrow}</Eyebrow>
      <h2
        id={id}
        className="mt-5 text-balance text-display-mobile sm:text-display lg:text-[60px] lg:leading-[1.05]"
      >
        {title}
      </h2>
      {children && <p className="mt-5 w-full text-balance text-body-lg text-muted sm:text-pretty">{children}</p>}
    </div>
  );
}
