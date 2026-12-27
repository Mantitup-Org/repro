const sketch = {
  "data-sketch": true,
  "aria-hidden": true,
  focusable: false,
  viewBox: "0 0 240 116",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  fill: "none",
  className: "relative w-full max-w-58.5 text-ink-soft",
} as const;

function Sharing() {
  return (
    <svg {...sketch}>
      <g transform="rotate(-7 88 65)">
        <path d="M39 50 81 17q5-4 10 0l42 33v46H39Z" className="fill-accent-soft" />
        <rect x="51" y="29" width="70" height="58" rx="5" className="fill-panel" />
        <path d="m74 40-8 7 8 7m23-14 8 7-8 7m-8-17-7 20" strokeWidth="2.6" />
        <path d="m39 50 47 29 47-29v43q0 5-5 5H44q-5 0-5-5Z" className="fill-accent" />
        <path d="m40 96 36-23m56 23L96 73" className="stroke-on-accent" />
      </g>
      <path d="M139 78c48 26 62-10 40-9-20 1-15 29 22 20" strokeDasharray="3 5" className="stroke-muted" />
      <g className="transition-transform duration-300 motion-safe:group-hover:translate-x-1 motion-safe:group-hover:-translate-y-1">
        <path d="m136 36 77-21-32 52-11-16-14 8 1-16Z" className="fill-panel" />
        <path d="m157 43 56-28-32 52-11-16 43-36" className="fill-accent" />
        <path d="m156 59 14-8" />
      </g>
      <path d="m29 35-9-4m16-5-5-9m131 1-2-8" />
    </svg>
  );
}

function Playground() {
  return (
    <svg {...sketch}>
      <g transform="rotate(-5 108 60)">
        <rect x="43" y="22" width="126" height="78" rx="7" className="fill-accent" />
        <rect x="38" y="17" width="126" height="78" rx="7" className="fill-panel" />
        <path d="M38 35h126M50 26h.1m8 0h.1m8 0h.1" />
        <g transform="translate(11 10) scale(.8)">
          <rect x="50" y="44" width="40" height="40" rx="4" className="fill-accent" />
          <path d="M56 57h13m-6.5 0v17m21-15c-3-4-11-3-11 2 0 6 11 3 11 9 0 5-8 6-12 2" strokeWidth="3" className="stroke-on-accent" />
        </g>
        <g transform="translate(111 61)" strokeWidth="1.7">
          <path d="M8-8h4q5 0 5 8t-5 8H8v4q0 5-8 5t-8-5V5q0-5 5-5H3q5 0 5-5Z" className="fill-panel" />
          <path d="M-8 8h-4q-5 0-5-8t5-8h4v-4q0-5 8-5t8 5v7q0 5-5 5H-3q-5 0-5 5Z" className="fill-accent" />
          <path d="M-8-8h8M8 8H0" />
          <path d="M-4-12.5h.1" strokeWidth="2.6" className="stroke-on-accent" />
          <path d="M4 12.5h.1" strokeWidth="2.6" />
        </g>
        <path d="M51 85h31m34 0h15" />
        <path d="m88 85 4-2 4 2 4-2 4 2 4-2 4 2" className="stroke-accent" />
      </g>
      <g className="transition-transform duration-300 motion-safe:group-hover:-translate-x-2 motion-safe:group-hover:translate-y-1">
        <g transform="rotate(38 170 61)">
          <path d="M160 23q0-5 5-5h10q5 0 5 5v63l-10 18-10-18Z" className="fill-panel" />
          <path d="M160 34h20v52h-20Z" className="fill-accent" />
          <path d="M160 29h20m-12 5v52" />
          <path d="m166 97 4 7 4-7Z" className="fill-ink-soft" />
        </g>
      </g>
      <path d="m204 56 11-5m-14 14 13 2M26 51l-9-4" />
    </svg>
  );
}

function TimeMachine() {
  return (
    <svg {...sketch}>
      <g transform="rotate(-8 88 55)">
        <rect x="39" y="27" width="69" height="69" rx="6" className="fill-accent" />
        <rect x="46" y="20" width="69" height="69" rx="6" className="fill-surface" />
        <rect x="53" y="13" width="69" height="69" rx="6" className="fill-panel" />
        <path d="M65 27h29m-29 13h42M65 52h27M65 65h17" />
        <path d="M65 40h25" strokeWidth="4" className="stroke-accent" />
      </g>
      <circle cx="145" cy="61" r="40" className="fill-panel" />
      <circle cx="145" cy="61" r="33" className="fill-accent-soft" />
      <path d="M145 33v4m0 48v4m-28-28h4m48 0h4" />
      <path d="M145 44v17l15 9" className="origin-[145px_61px] transition-transform duration-500 motion-safe:group-hover:-rotate-45" strokeWidth="3" />
      <circle cx="145" cy="61" r="4" className="fill-accent" />
      <path d="M193 75a50 50 0 0 0-74-57" strokeDasharray="4 6" />
      <path d="m121 9-4 11 12 1" />
      <path d="M128 79 110 91V79L92 91l18 12V91l18 12Z" className="fill-accent" />
      <path d="M210 39l7-5m-6 16 11-1" />
    </svg>
  );
}

function Environments() {
  return (
    <svg {...sketch}>
      <path d="M62 83h116M62 44h116" strokeDasharray="3 5" />
      {[-1, 1].map((side) => (
        <g key={side} transform={`translate(${120 + side * 66} 42) rotate(${side * 7})`}>
          <path d="M-15 33h30m-20 0V20H5v13" className="fill-surface" />
          <rect x="-34" y="-24" width="68" height="48" rx="5" className="fill-panel" />
          <path d="M-34 15h68" />
          <circle cy="-5" r="11" className="fill-accent" />
          <path d="m-5-5 3 4 7-8" className="stroke-on-accent" strokeWidth="2.5" />
        </g>
      ))}
      <g className="transition-transform duration-300 motion-safe:group-hover:-translate-y-1">
        <rect x="75" y="41" width="90" height="56" rx="5" className="fill-panel" />
        <rect x="82" y="48" width="76" height="40" rx="2" className="fill-accent" />
        <path d="m109 61-8 7 8 7m22-14 8 7-8 7m-8-18-6 22" className="stroke-on-accent" strokeWidth="3" />
        <path d="M63 96h114q-2 9-11 9H74q-9 0-11-9Z" className="fill-surface" />
        <path d="M111 96v3h18v-3" />
      </g>
      <path d="m107 27-6-9m19 5V10m13 17 6-9" />
    </svg>
  );
}

function Actions() {
  return (
    <svg {...sketch}>
      <path d="M51 58h132M76 58c15 0 6-33 23-33h37c17 0 9 33 25 33M76 58c15 0 6 33 23 33h37c17 0 9-33 25-33" />
      <g className="origin-[49px_58px] transition-transform duration-300 motion-safe:group-hover:scale-110">
        <circle cx="49" cy="58" r="24" className="fill-panel" />
        <circle cx="49" cy="58" r="18" className="fill-accent stroke-none" />
        <path d="M44 49v18l14-9Z" className="fill-panel" />
      </g>
      {[25, 58, 91].map((y) => (
        <g key={y} transform={`translate(118 ${y})`}>
          <rect x="-21" y="-11" width="42" height="22" rx="6" className="fill-panel" />
          <path d="m-12-4 4 4-4 4m8 0h8" />
          <circle cx="12" cy="-3" r="3.5" className="fill-accent" strokeWidth="1.5" />
        </g>
      ))}
      <rect x="173" y="40" width="37" height="37" rx="8" className="fill-accent" transform="rotate(7 191 58)" />
      <path d="m183 58 6 7 12-14" strokeWidth="3.5" className="stroke-on-accent" />
      <path d="m201 29 4-11m6 15 9-6m-197 2-7-7" />
    </svg>
  );
}

function ProductionErrors() {
  return (
    <svg {...sketch}>
      <path d="M12 70h17l7-16 8 28 9-40 8 28h119l6-16 9 28 8-30 5 18h19" />
      <path d="m80 84 5-32a35 35 0 0 1 70 0l5 32Z" className="fill-accent" />
      <path d="M94 58q0-18 14-25m-15 33-.3 2" className="stroke-panel" strokeWidth="4" />
      <path d="M120 40v18m0 10v1" className="stroke-on-accent" strokeWidth="6" />
      <rect x="75" y="80" width="90" height="13" rx="4" className="fill-panel" />
      <rect x="67" y="92" width="106" height="10" rx="5" className="fill-panel" />
      <path d="M85 86h14m54 0h.1m-8 0h.1" />
      <path d="m73 38-14-7m22-5-9-13m94 25 14-7m-22-5 9-13" className="origin-[120px_58px] transition-transform duration-300 motion-safe:group-hover:scale-110" strokeWidth="2.5" />
    </svg>
  );
}

export const overviewArt = {
  pro: Sharing,
  playground: Playground,
  "time-machine": TimeMachine,
  "environment-matrix": Environments,
  "github-actions": Actions,
  "production-errors": ProductionErrors,
};
