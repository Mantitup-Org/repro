import { cn } from "@/lib/cn";

/** Decorative line drawings. Positions stay stable across renders and theme changes. */
const drawing = {
  "data-sketch": true,
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  focusable: false,
} as const;

function Spark({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 34 34" className={className}>
      <path d="M17 2C16 13 13 16 2 17c11 1 14 4 15 15 1-11 4-14 15-15C21 16 18 13 17 2Z" className="fill-accent stroke-on-accent dark:stroke-accent" />
    </svg>
  );
}

function Shell({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 148 115" className={className}>
      <g transform="rotate(-13 74 58)">
        <rect x="27" y="26" width="98" height="72" rx="9" className="fill-accent" />
        <rect x="22" y="20" width="98" height="72" rx="9" className="fill-panel" />
        <path d="M22 39h98" />
        <path d="M33 30h.1m8 0h.1m8 0h.1" strokeWidth="4" />
        <path d="m38 54 11 10-11 10M57 74h19" strokeWidth="3.5" />
        <path d="M95 78h12M101 72h6" className="stroke-subtle" strokeWidth="1.5" />
      </g>
      <path d="m17 26-8-5m17-3-3-10m15 5 2-7" />
      <path d="M135 51h10m-5-5v10" className="stroke-subtle" />
    </svg>
  );
}

function BugTrail({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 218 133" className={className}>
      <path
        d="M73 85c27 24 76 5 75-25-1-25-36-19-33 9 4 36 78 19 87 57"
        className="stroke-muted"
        strokeWidth="1.7"
        strokeDasharray="4 7"
      />
      <g transform="translate(49 60) rotate(-38)" strokeWidth="2.5">
        <path d="M-8-19q-4-10-14-12M8-19q4-10 14-12M-17-2l-13-4-3-9M17-2l13-4 3-9M-17 8l-13 5M17 8l13 5M-13 17l-10 7v9M13 17l10 7v9" />
        <path d="M-13-8a13 13 0 0 1 26 0" className="fill-panel" />
        <path d="M-20 3q0-15 20-15T20 3v3a20 20 0 0 1-40 0Z" className="fill-accent" />
        <path d="M-19 0h38M0 0v25" className="stroke-on-accent" />
        <path d="M-11 5v1m22-1v1M-9 14v1m18-1v1" className="stroke-on-accent" strokeWidth="3.5" />
      </g>
      <path d="m10 54-6-1m10-11-7-6m18-2-2-8" className="stroke-accent" strokeWidth="3" />
    </svg>
  );
}

function Folder({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 162 140" className={className}>
      <g transform="translate(18 18) rotate(10 62 56)">
        <path d="M5 94V24q0-7 7-7h27l11 10h54q7 0 7 7v62H5Z" className="fill-accent" />
        <g transform="rotate(-19 52 47)">
          <rect x="24" y="10" width="67" height="83" rx="5" className="fill-surface" />
          <path d="M33 20h23m-23 8h40" className="stroke-muted" />
        </g>
        <path d="M38 70V6q0-4 4-4h39l18 17v51Z" className="fill-panel" />
        <path d="M81 2v17h18M48 16h19M48 25h34M48 34h23" />
        <path d="M5 95 1 50q0-6 6-6h36l10 8h63q6 0 5 6l-9 39q-1 6-8 6H13q-7 0-8-8Z" className="fill-accent" />
        <path d="m47 69-10 8 10 8m24-16 10 8-10 8M63 65l-8 23" strokeWidth="3" className="stroke-on-accent" />
      </g>
      <path d="M6 101h7m-3.5-3.5v7m121-72 8-9m-3 18 13-3" />
    </svg>
  );
}

function Lens({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 150 144" className={className}>
      <g transform="rotate(-10 75 72)">
        <path d="m83 83 23 23" strokeWidth="12" />
        <path d="m83 83 23 23" className="stroke-panel" strokeWidth="8" />
        <path d="m98 109 14-14 26 26a10 10 0 0 1-14 14Z" className="fill-accent" />
        <path d="m104 115 14-14" className="stroke-on-accent" />
        <circle cx="58" cy="56" r="41" className="fill-panel" />
        <circle cx="58" cy="56" r="34" className="fill-accent-soft" />
        <path d="M43 35q-6 3-9 11" strokeWidth="3" className="stroke-accent" />
        <path d="M51 40q-6 0-6 6v5q0 5-6 5 6 0 6 5v5q0 6 6 6m14-32q6 0 6 6v5q0 5 6 5-6 0-6 5v5q0 6-6 6" strokeWidth="2.7" />
      </g>
      <path d="m97 28 6-11m4 20 14-3M11 86l-5 4" />
    </svg>
  );
}

function Branch({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 88 82" className={className}>
      <g transform="rotate(-24 44 41)" strokeWidth="2.6">
        <path d="M26 14v54m0-4c0-31 36-5 36-39" />
        <circle cx="26" cy="14" r="7" className="fill-canvas" />
        <circle cx="26" cy="68" r="7" className="fill-canvas" />
        <circle cx="62" cy="22" r="8" className="fill-accent" />
      </g>
    </svg>
  );
}

/** The reduced project, ready to send. The drawing scales with the footer wordmark. */
export function FooterSketches() {
  return (
    <svg
      {...drawing}
      aria-hidden
      viewBox="0 0 1096 475"
      className="pointer-events-none absolute inset-0 size-full overflow-visible text-ink-soft"
    >
      <path
        d="M185 58C265 75 312 8 410 27S528 95 596 67C647 46 622-1 596 14S608 93 694 70C759 53 786 14 870 46"
        className="stroke-muted"
        strokeDasharray="5 9"
      />

      {/* A taped parcel above the first letter. */}
      <g transform="translate(110 38) rotate(-10) scale(.88)" strokeWidth="2.4">
        <path d="M0-53 53-27V29L0 54-53 29V-27Z" className="fill-panel" />
        <path d="M0 0 53-27V29L0 54Z" className="fill-surface-strong" />
        <path d="M-53-27 0 0v54" />
        <path d="m-35-36 52 27v21l9-8 9-1v-21l-52-27Z" className="fill-accent" />
        <path d="m-43 9 21 11m-21-2 13 7" strokeWidth="3" />
        <path d="m-69-14-13-2m16-11-12-9m22-2-5-12" />
      </g>

      {/* A folded paper plane. */}
      <g transform="translate(896 -10) scale(.91)" strokeWidth="2.5">
        <path d="M0 53 142 0 97 101 55 72 32 93 31 66Z" className="fill-accent" />
        <path d="M31 66 142 0 55 72 32 93Z" className="fill-panel" />
        <path d="m32 93 12-29 11 8" />
        <path d="M-2 82 15 72m-19 26 17-10m106-2 14-29" className="stroke-muted" />
      </g>

      {/* A pointer just below the amber full stop. */}
      <g transform="translate(1050 354) rotate(8) scale(.84)" strokeWidth="3">
        <path d="M4 5 71 51l-26 5 18 32-17 10-18-33L9 84Z" className="fill-accent" />
        <path d="M0 0 67 46l-26 5 18 32-17 10-18-33L5 79Z" className="fill-panel" />
        <path d="m-17-5-19 3m21 9-13 12m46-24 13-13" />
      </g>
    </svg>
  );
}

export function HeroSketches() {
  return (
    <div
      aria-hidden
      className="pointer-events-none absolute inset-0 -z-10 mx-auto max-w-[1520px] select-none text-ink-soft"
    >
      <Shell className="absolute top-2 left-[7%] w-[68px] sm:top-[clamp(0.5rem,3svh,3rem)] sm:left-[12%] sm:w-[clamp(5rem,min(15vw,14svh),8.25rem)]" />
      <BugTrail className="absolute top-1 right-[4%] w-[94px] sm:top-[min(2svh,2rem)] sm:right-[5%] sm:w-[clamp(7rem,min(21vw,20svh),13rem)] lg:right-[7%]" />
      <Folder className="absolute bottom-16 left-[6%] hidden w-[96px] sm:block lg:bottom-10 lg:left-[9%] lg:w-[130px] xl:bottom-[min(8svh,6rem)] xl:left-[7%] xl:w-[150px]" />
      <Lens className="absolute right-[7%] bottom-11 hidden w-[78px] sm:block lg:right-[12%] lg:bottom-12 lg:w-[108px] xl:right-[13%] xl:bottom-16 xl:w-[126px]" />

      <Spark className="absolute top-10 left-[38%] w-3 sm:top-[min(7svh,4rem)] sm:left-[35%] sm:w-4 lg:left-[33%] lg:w-5" />
      <Spark className="absolute right-[8%] bottom-4 w-4 sm:top-[46%] sm:bottom-auto sm:hidden xl:block xl:w-6" />
        <Spark className="absolute bottom-6 left-[11%] w-2.5 sm:bottom-[16%] sm:left-[23%] sm:w-4 lg:left-[calc(50%+12rem)]" />
      <svg {...drawing} viewBox="0 0 80 48" className="absolute top-[42%] left-[7%] hidden w-[64px] rotate-[-14deg] text-muted xl:block">
        <path d="M18 10 4 24l14 13m41-27 15 14-15 13M46 3 31 45" strokeWidth="2.8" />
      </svg>
      <svg {...drawing} viewBox="0 0 55 50" className="absolute top-[min(6svh,4rem)] right-[31%] hidden w-10 text-muted sm:block">
        <path d="M11 17h12m-6-6v12m20 10h8m-4-4v8" />
      </svg>
    </div>
  );
}

/** Flank the guides title on wide screens and sit above it on smaller ones. */
export function GuideSketches() {
  return (
    <div aria-hidden className="pointer-events-none absolute inset-0 -z-10 mx-auto max-w-[1240px] select-none text-ink-soft">
      <Shell className="absolute top-5 left-[6%] w-16 sm:top-6 sm:left-[8%] sm:w-20 lg:top-10 lg:left-[2%] xl:top-14 xl:left-[4%] xl:w-32" />
      <BugTrail className="absolute top-3 right-[3%] w-24 sm:right-[6%] sm:w-32 lg:top-8 lg:right-[1%] lg:w-28 xl:top-10 xl:w-48" />
      <Spark className="absolute top-12 left-[30%] w-3 lg:top-14 lg:left-[25%] lg:w-4" />
      <Spark className="absolute right-[14%] bottom-4 hidden w-5 lg:block" />
    </div>
  );
}

export function CaseStudySketches() {
  return (
    <div aria-hidden className="pointer-events-none absolute inset-0 -z-10 mx-auto max-w-[1240px] select-none text-ink-soft">
      <Lens className="absolute top-4 left-[7%] w-14 sm:left-[9%] sm:w-20 lg:top-12 lg:left-[3%] lg:w-24 xl:top-16 xl:left-[5%] xl:w-28" />
      <BugTrail className="absolute top-2 right-[2%] w-24 sm:top-3 sm:right-[5%] sm:w-32 lg:top-10 lg:right-[1%] lg:w-36 xl:top-14 xl:w-48" />
      <Spark className="absolute top-9 left-[29%] w-3 lg:top-14 lg:w-4" />
      <Spark className="absolute right-[12%] bottom-12 hidden w-5 lg:block xl:right-[17%]" />
    </div>
  );
}

/** Use the empty space between sections on the landing page, even on narrow screens. */
export function SectionSketch({ kind }: { kind: "branch" | "lens" | "bug" }) {
  return (
    <div aria-hidden className="pointer-events-none relative mx-auto max-w-[1400px] select-none text-muted opacity-65">
      {kind === "branch" && <Branch className="absolute left-[9%] w-14 -translate-y-1/3 sm:left-[15%] sm:w-20" />}
      {kind === "lens" && <Lens className="absolute right-[12%] w-12 -translate-y-1/2 rotate-12 sm:w-20" />}
      {kind === "bug" && <BugTrail className="absolute left-[16%] w-[76px] -translate-y-1/2 -scale-x-100 sm:w-[132px]" />}
    </div>
  );
}

/**
 * Keep artwork in the outer margins on reading pages and long desktop layouts.
 * Not on the home page: it has drawings of its own, and these would slide past
 * the pinned "How it works" stage. Not with `LongPageSketches`, which replace them.
 * They stay in place while the page scrolls, except on a page marked
 * `data-scroll-sketches`, where they move with the content. The outer box clips them where the
 * footer begins; it must be `clip`, because `hidden` would stop them sticking.
 */
export function SiteSketches() {
  return (
    <div
      aria-hidden
      className="pointer-events-none absolute inset-0 -z-10 mx-auto hidden max-w-[1740px] overflow-clip text-muted opacity-45 select-none xl:block hero-page:hidden! long-page:hidden!"
    >
      <div className="sticky top-(--header-height) h-[calc(100vh-var(--header-height))] scroll-sketches:static scroll-sketches:h-full">
        <Branch className="absolute top-[16%] right-[1.25%] w-[min(4.5vw,84px)] rotate-[32deg]" />
        <Spark className="absolute top-[38%] left-[4%] w-6" />
        <Shell className="absolute top-[63%] left-[1%] w-[min(5.5vw,100px)] rotate-[-10deg]" />
        <Spark className="absolute right-[3%] bottom-[14%] w-4" />
      </div>
    </div>
  );
}

/** Enough groups for the case study page; the outer box clips the rest. */
const longPageGroups = Array.from({ length: 8 }, (_, index) => index);

/**
 * Margin drawings that move with the content, repeated all the way down a long page. A class such as `top-80` starts them lower.
 * Put it last on the page: Next.js scrolls to the first element of a page it opens.
 */
export function LongPageSketches({ className }: { className?: string }) {
  return (
    <div
      aria-hidden
      data-long-page
      className={cn("pointer-events-none absolute inset-x-0 bottom-0 -z-10 mx-auto hidden max-w-[1740px] overflow-clip text-muted opacity-45 select-none [overflow-anchor:none] xl:block", className ?? "top-0")}
    >
      {longPageGroups.map((group) => (
        <div key={group} className="relative h-[1100px]">
          {group % 2 === 0 ? (
            <>
              <Branch className="absolute top-[130px] right-[1.25%] w-[min(4.5vw,84px)] rotate-[32deg]" />
              <Spark className="absolute top-[300px] left-[4%] w-6" />
              <Shell className="absolute top-[500px] left-[1%] w-[min(5.5vw,100px)] rotate-[-10deg]" />
              <Spark className="absolute top-[800px] right-[3%] w-4" />
            </>
          ) : (
            <>
              <Lens className="absolute top-[60px] left-[1.25%] w-[min(5vw,92px)]" />
              <Spark className="absolute top-[330px] right-[4%] w-6" />
              <Folder className="absolute top-[540px] right-[1%] w-[min(5.5vw,100px)]" />
              <Spark className="absolute top-[820px] left-[3%] w-4" />
            </>
          )}
        </div>
      ))}
    </div>
  );
}
