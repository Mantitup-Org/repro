const frame = {
  "data-sketch": true,
  viewBox: "0 0 260 116",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  className: "relative w-full max-w-[270px] text-ink-soft",
  "aria-hidden": true,
} as const;

function Cloud() {
  return (
    <svg {...frame}>
      <path d="M53 86a20 20 0 1 1 4-40 34 34 0 0 1 67-8 25 25 0 1 1 8 48Z" className="fill-accent" transform="translate(5 5)" />
      <path d="M53 86a20 20 0 1 1 4-40 34 34 0 0 1 67-8 25 25 0 1 1 8 48Z" className="fill-panel" />
      <path d="M92 68V36m-12 12 12-12 12 12" strokeWidth="3" />
      <path d="M114 61h81V39" strokeDasharray="4 6" />
      <g transform="rotate(9 185 70)">
        <path d="M168 62V49a17 17 0 0 1 34 0v13h-7V49a10 10 0 0 0-20 0v13Z" className="fill-surface" />
        <rect x="159" y="59" width="52" height="41" rx="7" className="fill-accent" />
        <circle cx="185" cy="76" r="4" className="fill-on-accent stroke-on-accent" />
        <path d="M185 78v9" strokeWidth="3" className="stroke-on-accent" />
      </g>
      <path d="m215 45 10-7m-5 18 14-1M37 32l-8-8" />
    </svg>
  );
}

function Discussion() {
  return (
    <svg {...frame}>
      <g transform="rotate(-7 103 55)">
        <path d="M46 20h100q7 0 7 7v44q0 7-7 7H88L66 96V78H46q-7 0-7-7V27q0-7 7-7Z" className="fill-panel" />
        <path d="m66 38-10 10 10 10m29-20 10 10-10 10M85 35l-9 26" strokeWidth="3" />
        <path d="M117 41h22m-22 12h12" className="stroke-muted" />
      </g>
      <g transform="rotate(7 170 69)">
        <path d="M133 44h77q7 0 7 7v31q0 7-7 7h-11v15l-19-15h-47q-7 0-7-7V51q0-7 7-7Z" className="fill-accent" />
        <path d="M155 66h.1m16 0h.1m16 0h.1" strokeWidth="7" className="stroke-on-accent" />
      </g>
      <path d="M174 25l6-12m4 19 14-6m-170 28-9-2" />
    </svg>
  );
}

function Test() {
  return (
    <svg {...frame}>
      <g transform="rotate(-6 102 59)">
        <rect x="46" y="25" width="118" height="76" rx="7" className="fill-accent" />
        <rect x="41" y="20" width="118" height="76" rx="7" className="fill-panel" />
        <path d="M41 38h118M56 53h20m-12 12h51m-51 11h35M56 86h13" />
        <path d="M52 29h.1m8 0h.1m8 0h.1" strokeWidth="4" />
      </g>
      <g transform="rotate(9 182 58)">
        <path d="M167 17v29l-24 41q-6 12 8 12h62q14 0 8-12l-24-41V17Z" className="fill-panel" />
        <path d="M160 68q12-6 22 0t21 0l13 22q2 4-4 4h-60q-6 0-4-4Z" className="fill-accent stroke-none" />
        <rect x="161" y="11" width="42" height="8" rx="4" className="fill-surface" />
        <path d="m173 81 6 6 12-14" strokeWidth="3" className="stroke-on-accent" />
        <circle cx="178" cy="42" r="3" /><circle cx="188" cy="55" r="4" />
      </g>
    </svg>
  );
}

function Matrix() {
  return (
    <svg {...frame}>
      <path d="M89 58h47m-28 0c20 0 3-37 28-37m-28 37c20 0 3 37 28 37" />
      <g transform="rotate(-8 60 58)">
        <rect x="34" y="32" width="56" height="56" rx="9" className="fill-accent" />
        <rect x="29" y="27" width="56" height="56" rx="9" className="fill-panel" />
        <path d="M50 42v26l20-13Z" className="fill-accent" />
      </g>
      {[21, 58, 95].map((y) => (
        <g key={y} transform={`translate(136 ${y})`}>
          <rect y="-13" width="91" height="26" rx="6" className="fill-panel" />
          <path d="M11 0h38" className="stroke-muted" />
          <circle cx="74" r="9" className="fill-accent stroke-none" />
          <path d="m70 0 3 3 5-6" className="stroke-on-accent" />
        </g>
      ))}
    </svg>
  );
}

export const proArt = { share: Cloud, review: Discussion, test: Test, ci: Matrix };
