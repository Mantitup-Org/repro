const frame = {
  "data-sketch": true,
  viewBox: "0 0 76 68",
  fill: "none",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  className: "h-12 shrink-0 stroke-ink-soft sm:h-14",
  "aria-hidden": true,
} as const;

export function LinesArt() {
  return (
    <svg {...frame}>
      <g transform="rotate(-9 36 34)">
        <rect x="13" y="10" width="48" height="47" rx="5" className="fill-accent" />
        <rect x="9" y="6" width="48" height="47" rx="5" className="fill-panel" />
        <path d="M9 18h48M17 26h12m-6 7h21m-21 7h10m-16 7h8" />
        <path d="M16 12h.1m6 0h.1m6 0h.1" strokeWidth="3" />
      </g>
      <circle cx="55" cy="47" r="13" className="fill-accent" />
      <path d="M55 40v13m-6-6 6 6 6-6" strokeWidth="2.5" className="stroke-on-accent" />
      <path d="m62 15 5-5m-2 12 6-1" />
    </svg>
  );
}

export function FilesArt() {
  return (
    <svg {...frame}>
      <g transform="rotate(7 36 34)">
        <path d="M9 55V20q0-4 4-4h13l6 6h26q4 0 4 4v29Z" className="fill-accent" />
        <path d="m19 41 2-30 30 2-2 31Z" className="fill-surface" />
        <path d="M27 41V6h22l9 9v26Z" className="fill-panel" />
        <path d="M49 6v9h9M33 17h9m-9 6h18" />
        <path d="M10 55 5 32q0-3 4-3h18l5 5h34q4 0 3 4l-4 18q-1 4-5 4H15q-4 0-5-5Z" className="fill-accent" />
        <path d="M19 48h14" strokeWidth="3" className="stroke-on-accent" />
      </g>
      <path d="m11 10-5-4m12 1-1-5" />
    </svg>
  );
}

export function PackagesArt() {
  return (
    <svg {...frame}>
      <path d="M10 19 35 6l25 13v29L35 62 10 48Z" className="fill-panel" />
      <path d="M10 19 35 32l25-13v29L35 62V32Z" className="fill-surface" />
      <path d="m18 15 25 13v11l5-5 4 1V23L27 10Z" className="fill-accent" />
      <path d="m17 39 11 6m-11-1 6 3" />
      <circle cx="58" cy="46" r="13" className="fill-accent" />
      <path d="M52 46h12" className="stroke-on-accent" strokeWidth="3" />
      <path d="m62 11 4-6m0 12 6-2" />
    </svg>
  );
}

export function TimeArt() {
  return (
    <svg {...frame}>
      <g transform="rotate(12 40 36)">
        <path d="M38 7h6v11h-6zm19 13 5-6 4 4-5 6" className="fill-panel" />
        <rect x="33" y="3" width="16" height="6" rx="2" className="fill-accent" />
        <circle cx="44" cy="40" r="24" className="fill-accent" />
        <circle cx="40" cy="38" r="24" className="fill-panel" />
        <path d="M40 38V20a18 18 0 0 1 18 18Z" className="fill-accent stroke-none" />
        <path d="M40 20v3m18 15h-3M40 56v-3M22 38h3m15 0 10-12" />
        <circle cx="40" cy="38" r="2" className="fill-ink" />
      </g>
      <path d="M6 27h7M2 37h9M8 47h5" />
    </svg>
  );
}
