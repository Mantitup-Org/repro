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

/** Keep the final phrase and its brush stroke together as the title wraps. */
export function UnderlinedTitle({
  title,
  words = 1,
  double = false,
}: {
  title: string;
  words?: number;
  double?: boolean;
}) {
  const phrase = title.split(" ").slice(-words).join(" ");
  return (
    <>
      {title.slice(0, -phrase.length)}
      <span className="relative isolate whitespace-nowrap">
        {phrase}
        <svg
          aria-hidden
          viewBox="0 0 500 30"
          preserveAspectRatio="none"
          className={cn(
            "pointer-events-none absolute left-0 -z-10 w-full fill-accent",
            double ? "-bottom-[0.06em] h-[0.39em]" : "-bottom-[0.01em] h-[0.28em]",
          )}
        >
          <path d="M3 21C98 2 331-6 480 11Q503 14 495 21C366 7 147 11 6 26Q-2 27 3 21Z" />
          {double && <path d="M249 21Q363 9 462 25Q466 28 460 28Q360 18 249 24Q244 23 249 21Z" />}
        </svg>
      </span>
    </>
  );
}

/** The label, title and introduction at the top of a home page section, centred. */
export function SectionIntro({
  eyebrow,
  title,
  underlineLast,
  children,
  id,
  className,
}: {
  eyebrow: string;
  title: string;
  /** Number of words to underline at the end of the title. */
  underlineLast?: number;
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
        className="mt-5 text-balance text-[clamp(1.75rem,1rem+3.6vw,3.75rem)] leading-[1.1] tracking-tight"
      >
        {underlineLast ? <UnderlinedTitle title={title} words={underlineLast} /> : title}
      </h2>
      {children && <p className="mt-5 w-full text-balance text-body-lg text-muted sm:text-pretty">{children}</p>}
    </div>
  );
}
