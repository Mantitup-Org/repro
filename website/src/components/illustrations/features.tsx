const drawing = {
  "data-sketch": true,
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  "aria-hidden": true,
  focusable: false,
} as const;

const scene = {
  ...drawing,
  viewBox: "0 0 300 132",
  className: "relative h-full w-full max-w-80 text-ink-soft",
};

function Detection() {
  return (
    <svg {...scene}>
      <g transform="rotate(-6 137 66)">
        <rect x="76" y="31" width="129" height="82" rx="8" className="fill-accent" />
        <rect x="70" y="25" width="129" height="82" rx="8" className="fill-panel" />
        <path d="M70 44h129" />
        <path d="M81 35h.1m8 0h.1m8 0h.1" strokeWidth="4" />
        <path d="m84 56 7 6-7 6m15-6h31M84 80h49m-49 9h24" strokeWidth="3" />
        <path d="M139 62h14m-36 27h12" className="stroke-subtle" />
      </g>
      <g className="transition-transform duration-500 ease-out motion-safe:group-hover:-translate-x-3 motion-safe:group-hover:-translate-y-1">
        <path d="m196 90 26 23" strokeWidth="13" />
        <path d="m196 90 26 23" className="stroke-accent" strokeWidth="9" />
        <circle cx="175" cy="70" r="32" className="fill-panel" />
        <circle cx="175" cy="70" r="26" className="fill-accent-soft" />
        <path d="m168 61-4-6m18 6 4-6m-21 13-6-2m6 10-6 3m26-11 6-2m-6 10 6 3" />
        <rect x="165" y="60" width="20" height="24" rx="10" className="fill-accent" />
        <path d="M166 69h18m-9 0v14" className="stroke-on-accent" />
      </g>
      <path d="m57 47-10-4m15-5-6-11m161 35 11-6m-7 16h13" />
    </svg>
  );
}

function Reduction() {
  return (
    <svg {...scene}>
      <g className="transition-transform duration-500 ease-out motion-safe:group-hover:translate-x-2">
        <rect x="49" y="30" width="63" height="81" rx="5" transform="rotate(-12 80 70)" className="fill-accent" />
        <rect x="59" y="25" width="63" height="81" rx="5" transform="rotate(-5 90 66)" className="fill-surface" />
        <path d="M76 20h43l15 15v62q0 5-5 5H76q-5 0-5-5V25q0-5 5-5Z" className="fill-panel" />
        <path d="M119 20v15h15M82 36h19M82 49h35M89 59h32m-32 9h16m-23 9h32m-32 10h13" />
        <path d="M42 34 31 26m22 1-4-10" />
      </g>
      <path d="M150 63h36m-9-9 9 9-9 9" strokeWidth="2.7" />
      <path d="M145 53h17m-10 20h9" className="stroke-muted" strokeDasharray="3 5" />
      <g transform="rotate(8 225 66)">
        <path d="M203 39h32l13 13v43h-45Z" className="fill-accent" transform="translate(4 4)" />
        <path d="M203 39h32l13 13v43h-45Z" className="fill-panel" />
        <path d="M235 39v13h13" />
        <rect x="209" y="60" width="33" height="22" rx="4" className="fill-accent stroke-none" />
        <path d="m218 67-4 4 4 4m15-8 4 4-4 4m-6-10-4 12" className="stroke-on-accent" />
      </g>
      <path d="m248 36 7-10m1 20 13-4m-10 13 8 2" />
    </svg>
  );
}

function Verification() {
  return (
    <svg {...scene}>
      <g transform="rotate(-7 145 66)">
        <rect x="102" y="21" width="85" height="94" rx="8" className="fill-accent" />
        <rect x="109" y="28" width="71" height="80" rx="4" className="fill-panel" />
        <path d="M125 34V20h11a9 9 0 0 1 18 0h10v14Z" className="fill-surface" />
        <circle cx="145" cy="20" r="2" />
        {[51, 69, 87].map((y) => (
          <g key={y} transform={`translate(119 ${y})`}>
            <path d="m0 0 4 4 7-9" strokeWidth="2.5" />
            <path d="M19 0h26" />
          </g>
        ))}
      </g>
      <path d="M85 91a36 36 0 0 1 2-49" strokeDasharray="4 6" className="stroke-muted" />
      <path d="m76 42 13-3-1 13m116-11 9-11m-4 22 14-3" />
      <g className="origin-[190px_84px] transition-transform duration-300 ease-out motion-safe:group-hover:scale-110">
        <circle cx="190" cy="84" r="27" className="fill-panel" />
        <circle cx="190" cy="84" r="21" className="fill-accent stroke-none" />
        <path d="m179 84 8 8 14-17" strokeWidth="4" className="stroke-on-accent" />
      </g>
    </svg>
  );
}

export const featureArt = { failures: Detection, process: Reduction, verification: Verification };

const icon = {
  ...drawing,
  viewBox: "0 0 52 52",
  className: "w-11 shrink-0 text-ink-soft transition-transform duration-300 ease-out motion-safe:group-hover:-translate-y-1",
};

function Folder() {
  return (
    <svg {...icon}>
      <path d="M6 39V12q0-3 3-3h12l5 5h16q3 0 3 3v22Z" className="fill-panel" />
      <path d="m4 20 4 22h36l5-22Z" className="fill-accent" />
      <path d="m20 27-5 4 5 4m12-8 5 4-5 4m-4-10-4 12" className="stroke-on-accent" />
    </svg>
  );
}

function History() {
  return (
    <svg {...icon}>
      <path d="M14 12v29m0-4c0-16 23-2 23-21" strokeWidth="2.5" />
      <circle cx="14" cy="10" r="6" className="fill-panel" />
      <circle cx="14" cy="41" r="6" className="fill-panel" />
      <circle cx="37" cy="14" r="8" className="fill-accent" />
    </svg>
  );
}

function PackageSearch() {
  return (
    <svg {...icon}>
      <path d="M4 14 22 5l18 9v20l-18 9-18-9Z" className="fill-panel" />
      <path d="m4 14 18 9 18-9M22 23v20m-9-33 18 9v6" />
      <path d="m39 38 8 8" strokeWidth="5" />
      <circle cx="34" cy="33" r="10" className="fill-accent" />
      <path d="M30 32q0-3 4-4" className="stroke-on-accent" />
    </svg>
  );
}

function Issue() {
  return (
    <svg {...icon}>
      <path d="M7 7h32q5 0 5 5v22q0 5-5 5H23L12 47v-8H7q-4 0-4-5V12q0-5 4-5Z" className="fill-panel" />
      <path d="M11 16h18m-18 7h13m-13 7h8" />
      <path d="m26 35 2-9 16-16 6 6-16 16Z" className="fill-accent" />
      <path d="m29 26 5 5" className="stroke-on-accent" />
    </svg>
  );
}

function Agent() {
  return (
    <svg {...icon}>
      <path d="M26 10v7M4 25v10m44-10v10" strokeWidth="3" />
      <circle cx="26" cy="7" r="4" className="fill-accent" />
      <rect x="8" y="16" width="36" height="27" rx="8" className="fill-panel" />
      <rect x="13" y="22" width="26" height="15" rx="6" className="fill-accent" />
      <path d="M21 28v3m10-3v3" strokeWidth="3" className="stroke-on-accent" />
    </svg>
  );
}

function Shield() {
  return (
    <svg {...icon}>
      <path d="M26 4 44 11v12q0 16-18 24Q8 39 8 23V11Z" className="fill-panel" />
      <path d="M20 24v-5a6 6 0 0 1 12 0v5" />
      <rect x="16" y="22" width="20" height="14" rx="3" className="fill-accent" />
      <path d="M26 28v3" strokeWidth="3" className="stroke-on-accent" />
    </svg>
  );
}

function WrongOutput() {
  return (
    <svg {...icon}>
      <g transform="rotate(-5 24 24)">
        <rect x="4" y="7" width="39" height="33" rx="5" className="fill-panel" />
        <path d="M4 16h39M10 12h.1m5 0h.1M11 22l5 4-5 4m9 0h5" />
      </g>
      <circle cx="37" cy="36" r="11" className="fill-accent" />
      <path d="m33 32 8 8m0-8-8 8" strokeWidth="2.7" className="stroke-on-accent" />
    </svg>
  );
}

function Replay() {
  return (
    <svg {...icon}>
      <path d="M15 16a16 16 0 0 1 28 9m-6 11a16 16 0 0 1-28-9" />
      <path d="m15 8-1 9 9-1m14 28 1-9-9 1" />
      <rect x="3" y="19" width="31" height="16" rx="5" className="fill-panel" />
      <circle cx="11" cy="27" r="3" className="fill-accent" />
      <path d="M19 27h7" />
      <circle cx="37" cy="26" r="11" className="fill-accent" />
      <path d="M34 21v10l8-5Z" className="fill-on-accent stroke-on-accent" />
    </svg>
  );
}

export const featureIcons = {
  output: Folder,
  bisect: History,
  dependencies: PackageSearch,
  issue: Issue,
  mcp: Agent,
  safety: Shield,
  wrong: WrongOutput,
  api: Replay,
};
