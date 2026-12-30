const frame = {
  "data-sketch": true,
  viewBox: "0 0 96 76",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  "aria-hidden": true,
  className: "h-full w-full",
} as const;

export function Capture() {
  return (
    <svg {...frame}>
      <g transform="rotate(-6 40 36)">
        <rect x="8" y="12" width="61" height="46" rx="5" className="fill-panel" />
        <path d="M8 24h61M18 34l6 5-6 5m11 0h7" />
        <path d="M15 18h.1m6 0h.1m6 0h.1" strokeWidth="3" />
      </g>
      <path d="m67 51 16 15" strokeWidth="7" />
      <circle cx="57" cy="41" r="17" className="fill-accent" />
      <path d="M57 32v10m0 7v.1" strokeWidth="3.5" className="stroke-on-accent" />
      <path d="m75 22 6-7m-2 14 8-2" />
    </svg>
  );
}

export function Reduce() {
  return (
    <svg {...frame}>
      <g transform="rotate(7 57 35)">
        <path d="M33 8h45v57H33Z" className="fill-panel" />
        <path d="M43 18h12m-12 7h24M43 48h24m-24 7h15" />
        <path d="M35 36h50" strokeDasharray="3 5" />
      </g>
      <path d="m22 44 32-19M23 29l31 17" strokeWidth="3" />
      <g className="fill-accent">
        <circle cx="16" cy="25" r="8" />
        <circle cx="16" cy="48" r="8" />
      </g>
      <circle cx="35" cy="36" r="3" className="fill-panel" />
    </svg>
  );
}

function Check() {
  return (
    <svg {...frame}>
      <g transform="rotate(-6 40 39)">
        <rect x="19" y="10" width="47" height="58" rx="5" className="fill-panel" />
        <rect x="32" y="6" width="21" height="10" rx="3" className="fill-accent" />
        <path d="m26 28 3 3 6-7m6 4h15M26 39l7 7m0-7-7 7m15-4h11M26 55l3 3 6-7m6 4h10" />
      </g>
      <circle cx="68" cy="51" r="17" className="fill-accent" />
      <path d="m60 51 6 6 10-12" className="stroke-on-accent" strokeWidth="3" />
      <path d="m76 26 4-7m1 12 8-4" />
    </svg>
  );
}

export function Export() {
  return (
    <svg {...frame}>
      <path d="M11 25q0-5 5-5h20l7 7h32v36H11Z" className="fill-panel" />
      <g transform="rotate(9 56 32)">
        <path d="M35 9h40v42H35Z" className="fill-panel" />
        <path d="m46 21-5 5 5 5m18-10 5 5-5 5m-6-14-5 16" />
      </g>
      <path d="m11 63 8-23q1-4 6-4h61l-9 27Z" className="fill-accent" />
      <path d="M28 45h13" className="stroke-on-accent" />
      <path d="m22 12-3-7m-4 11-8-4" />
    </svg>
  );
}

export const processArt = [Capture, Reduce, Check, Export];
