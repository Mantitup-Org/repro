/**
 * Line illustrations for the safety section. They use the palette through
 * Tailwind's fill and stroke utilities, so they follow the design tokens.
 */
const frame = {
  viewBox: "0 0 240 160",
  fill: "none",
  strokeWidth: 1.5,
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
  className: "h-full w-auto",
  "aria-hidden": true,
};

/** The original project behind, Repro's copy in front. */
export function CopyArt() {
  return (
    <svg {...frame}>
      <rect x="28" y="24" width="124" height="84" rx="8" className="fill-surface stroke-border-strong" />
      <line x1="28" y1="42" x2="152" y2="42" className="stroke-border-strong" />
      <path d="M44 120v10a6 6 0 0 0 6 6h20" strokeDasharray="3 4" className="stroke-muted" />
      <path d="M68 131l6 5-6 5" className="stroke-muted" />
      <rect x="78" y="50" width="134" height="90" rx="8" className="fill-panel stroke-ink" />
      <line x1="78" y1="68" x2="212" y2="68" className="stroke-ink" />
      <circle cx="91" cy="59" r="1.8" className="fill-ink" />
      <circle cx="99" cy="59" r="1.8" className="fill-ink" />
      <circle cx="107" cy="59" r="1.8" className="fill-ink" />
      <line x1="94" y1="84" x2="150" y2="84" className="stroke-ink" />
      <line x1="104" y1="98" x2="180" y2="98" className="stroke-muted" />
      <line x1="104" y1="112" x2="146" y2="112" className="stroke-muted" />
      <line x1="94" y1="126" x2="164" y2="126" className="stroke-ink" />
      <circle cx="212" cy="50" r="15" className="fill-accent stroke-on-accent" />
      <path d="M205 50l5 5 9-10" strokeWidth="2" className="stroke-on-accent" />
    </svg>
  );
}

/** A secrets file left outside the copy. */
export function SecretsArt() {
  return (
    <svg {...frame}>
      <rect x="20" y="34" width="112" height="100" rx="8" className="fill-panel stroke-ink" />
      <line x1="20" y1="52" x2="132" y2="52" className="stroke-ink" />
      <circle cx="33" cy="43" r="1.8" className="fill-ink" />
      <circle cx="41" cy="43" r="1.8" className="fill-ink" />
      <circle cx="49" cy="43" r="1.8" className="fill-ink" />
      <line x1="36" y1="72" x2="96" y2="72" className="stroke-ink" />
      <line x1="44" y1="88" x2="112" y2="88" className="stroke-muted" />
      <line x1="44" y1="104" x2="84" y2="104" className="stroke-muted" />
      <line x1="36" y1="120" x2="104" y2="120" className="stroke-ink" />
      <line x1="136" y1="84" x2="164" y2="84" strokeDasharray="3 4" className="stroke-muted" />
      <circle cx="150" cy="84" r="9" className="fill-panel stroke-ink" />
      <path d="M146.5 80.5l7 7M153.5 80.5l-7 7" className="stroke-ink" />
      <path
        d="M170 42h36l14 14v70a6 6 0 0 1-6 6h-44a6 6 0 0 1-6-6V48a6 6 0 0 1 6-6z"
        strokeDasharray="4 4"
        className="fill-surface stroke-border-strong"
      />
      <path d="M206 42v14h14" className="stroke-border-strong" />
      <path d="M183 84v-7a10 10 0 0 1 20 0v7" className="stroke-ink" />
      <rect x="177" y="84" width="32" height="26" rx="5" className="fill-accent stroke-on-accent" />
      <circle cx="193" cy="95" r="3" className="fill-on-accent stroke-on-accent" />
      <line x1="193" y1="98" x2="193" y2="103" className="stroke-on-accent" />
      <text x="193" y="124" textAnchor="middle" className="fill-muted stroke-none font-mono text-[10px]">
        .env
      </text>
    </svg>
  );
}

/** A laptop with a check, and a cloud that is crossed out. */
export function LocalArt() {
  return (
    <svg {...frame}>
      <rect x="50" y="34" width="116" height="80" rx="7" className="fill-panel stroke-ink" />
      <path d="M32 122h152l-10 14H42z" className="fill-surface stroke-ink" />
      <line x1="94" y1="129" x2="122" y2="129" className="stroke-muted" />
      <circle cx="108" cy="74" r="24" strokeDasharray="3 4" className="stroke-ink" />
      <circle cx="108" cy="74" r="15" className="fill-accent stroke-on-accent" />
      <path d="M101 74l5 5 9-10" strokeWidth="2" className="stroke-on-accent" />
      <path
        d="M187 58a10 10 0 0 1 1-20 14 14 0 0 1 27 2 9 9 0 0 1 1 18z"
        className="fill-panel stroke-border-strong"
      />
      <line x1="184" y1="28" x2="222" y2="66" strokeWidth="2" className="stroke-ink" />
    </svg>
  );
}
