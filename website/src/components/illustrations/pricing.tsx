import type { Plan } from "@/types/pricing";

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

function Tag({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 190 152" className={className}>
      <g transform="translate(51 33) rotate(23 38 48)">
        <path d="M0 26 24 2h28l24 24v68q0 6-6 6H6q-6 0-6-6Z" className="fill-accent" transform="translate(6 4)" />
        <path d="M0 26 24 2h28l24 24v68q0 6-6 6H6q-6 0-6-6Z" className="fill-panel" />
        <circle cx="38" cy="17" r="5" className="fill-canvas" />
        <circle cx="38" cy="59" r="21" className="fill-accent" />
        <path d="M45 52c-4-6-15-4-15 2 0 7 16 3 16 10 0 6-12 8-16 2m8-21v28" className="stroke-on-accent" strokeWidth="3" />
        <path d="M13 84v6m5-6v6m5-6v6m8-6v6m4-6v6m6-6v6m8-6v6m5-6v6m8-6v6" className="stroke-muted" />
      </g>
      <path d="M101 53C116 20 53 1 50 23S106 14 13 9" />
      <path d="m31 101-15 4m18 6-7 8m-1-27-9-2" />
      <path d="M155 39h13m-6.5-6.5v13m-15 54h7m-3.5-3.5v7" className="stroke-muted" />
    </svg>
  );
}

function Clock({ className }: { className: string }) {
  return (
    <svg {...drawing} viewBox="0 0 186 147" className={className}>
      <g transform="rotate(-13 92 73)">
        <circle cx="98" cy="80" r="48" className="fill-accent" />
        <circle cx="92" cy="74" r="48" className="fill-panel" />
        <circle cx="92" cy="74" r="38" className="fill-accent-soft" />
        <path d="M92 43v4m31 27h-4M92 105v-4M61 74h4" />
        <path d="M92 53v21l14 12" strokeWidth="3.5" />
        <circle cx="92" cy="74" r="4" className="fill-accent" />
      </g>
      <path d="M34 87a60 60 0 0 1 93-62" className="stroke-muted" strokeDasharray="4 7" />
      <path d="m20 78 15 13 7-17m105-41 12-10m-7 21 15-3m-29-16 4-10" />
      <path d="M27 115h11m-5.5-5.5v11m116-3h7" className="stroke-muted" />
    </svg>
  );
}

export function PricingSketches() {
  return (
    <div aria-hidden className="pointer-events-none absolute inset-0 -z-10 mx-auto max-w-[1520px] select-none text-ink-soft">
      <Tag className="absolute left-[5%] top-1 w-20 sm:left-[8%] sm:top-2 sm:w-24 lg:left-[4%] lg:top-7 lg:w-[12%] xl:left-[6%] short:top-2" />
      <Clock className="absolute right-[5%] top-0 w-[76px] sm:right-[8%] sm:w-24 lg:right-[4%] lg:top-6 lg:w-[12%] xl:right-[6%] short:top-1" />
      <Spark className="absolute left-[31%] top-10 w-3 sm:left-[29%] sm:top-14 sm:w-5 short:top-7" />
      <Spark className="absolute bottom-4 right-[15%] w-3 sm:right-[20%] sm:w-4 lg:bottom-6 lg:right-[13%]" />
      <svg {...drawing} viewBox="0 0 55 50" className="absolute right-[30%] top-[12%] hidden w-10 text-muted sm:block">
        <path d="M11 17h12m-6-6v12m20 10h8m-4-4v8" />
      </svg>
    </div>
  );
}

export function PlanSketch({ plan }: { plan: Plan["id"] }) {
  return (
    <svg
      {...drawing}
      aria-hidden
      viewBox="0 0 168 120"
      className="pointer-events-none absolute right-3 top-1/2 w-[28%] max-w-36 -translate-y-1/2 text-ink-soft sm:right-5 lg:right-7"
    >
      {plan === "free" ? (
        <>
          <g transform="rotate(-9 76 57)">
            <rect x="28" y="24" width="101" height="73" rx="8" className="fill-accent" />
            <rect x="23" y="19" width="101" height="73" rx="8" className="fill-surface" />
            <path d="M23 38h101" />
            <path d="M34 29h.1m8 0h.1m8 0h.1" strokeWidth="4" />
            <path d="m39 53 12 11-12 11m20 0h14" strokeWidth="3.5" />
          </g>
          <g transform="rotate(8 116 86)">
            <path d="M83 104V65q0-5 5-5h16l7 7h32q5 0 5 5v32Z" className="fill-accent" />
            <path d="M90 88V70h39l11 10v8" className="fill-panel" />
            <path d="m80 82 3 22q1 4 5 4h56q4 0 5-4l4-22q0-4-4-4H84q-4 0-4 4Z" className="fill-accent" />
            <path d="m109 88-6 5 6 5m14-10 6 5-6 5m-5-12-4 14" className="stroke-on-accent" strokeWidth="2.5" />
          </g>
          <path d="m130 21 7-10m0 19 13-4M10 71h8m-4-4v8" />
        </>
      ) : (
        <>
          <path d="M33 85a22 22 0 0 1 4-44 34 34 0 0 1 66-5 25 25 0 1 1 7 49Z" className="fill-accent" transform="translate(5 6)" />
          <path d="M33 85a22 22 0 0 1 4-44 34 34 0 0 1 66-5 25 25 0 1 1 7 49Z" className="fill-surface" />
          <path d="m55 53 24-13m-24 13 24 13" strokeWidth="3" />
          <circle cx="53" cy="53" r="7" className="fill-accent" />
          <circle cx="80" cy="39" r="7" className="fill-accent" />
          <circle cx="80" cy="67" r="7" className="fill-accent" />
          <g transform="rotate(10 124 84)">
            <path d="M108 76v-9a16 16 0 0 1 32 0v9h-7v-9a9 9 0 0 0-18 0v9Z" className="fill-panel" />
            <rect x="100" y="74" width="48" height="35" rx="6" className="fill-accent" />
            <circle cx="124" cy="89" r="4" className="fill-on-accent stroke-on-accent" />
            <path d="M124 91v7" strokeWidth="3" className="stroke-on-accent" />
          </g>
          <path d="m21 34-11-5m20-2-5-12m115 12h12m-6-6v12M41 104h7m-3.5-3.5v7" />
        </>
      )}
    </svg>
  );
}
