import { BugIcon, MagnifierBugIcon } from "@solar-icons/react/linear";

const frame = {
  "data-sketch": true,
  viewBox: "0 0 340 128",
  fill: "none",
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
  strokeWidth: 1.6,
  className: "relative w-full max-w-[360px] stroke-ink-soft",
  "aria-hidden": true,
};

/** A branch rejoins the main line at the first failing commit. */
export function HistoryArt() {
  return (
    <svg {...frame}>
      <path d="M10 76H330" strokeDasharray="3 6" className="stroke-subtle" />
      <path d="M42 76H298" />
      <path d="M88 76C114 76 101 32 130 32H178C207 32 194 76 220 76" className="stroke-muted" />
      {[42, 88, 136, 176, 262, 298].map((x) => (
        <circle key={x} cx={x} cy="76" r="5" className="fill-panel" />
      ))}
      <g className="fill-panel stroke-muted">
        <circle cx="130" cy="32" r="5" />
        <circle cx="178" cy="32" r="5" />
      </g>
      <g className="origin-[220px_76px] transition-transform duration-300 motion-safe:group-hover:scale-110">
        <circle cx="220" cy="76" r="25" className="fill-accent-soft stroke-accent-line" />
        <circle cx="220" cy="76" r="18" className="fill-accent stroke-none" />
        <svg x="208" y="64" width="24" height="24" viewBox="0 0 24 24">
          <BugIcon size={24} className="text-on-accent" />
        </svg>
      </g>
      <text x="220" y="119" textAnchor="middle" className="fill-accent-ink stroke-none font-mono text-[12px]">
        f0c2b16
      </text>
    </svg>
  );
}

/** An npm package at two versions, with the working rollback highlighted. */
export function RollbackArt() {
  return (
    <svg {...frame}>
      {[80, 260].map((x, i) => (
        <g key={x} transform={`translate(${x} 59)`}>
          <path d="M0-36 37-17V22L0 41-37 22V-17Z" className={i ? "fill-accent stroke-on-accent" : "fill-surface"} />
          <path d="M-37-17 0 2 37-17M0 2V41M-18-27 19-8V6L10 11V-3L-27-22" className={i ? "stroke-on-accent" : ""} />
          <path d="M-26 13l12 6" className={i ? "stroke-on-accent" : "stroke-muted"} />
          <text y="60" textAnchor="middle" className="fill-muted stroke-none font-mono text-[12px]">
            {i ? "v7.0.0" : "v7.1.0"}
          </text>
        </g>
      ))}
      <g className="transition-transform duration-300 motion-safe:group-hover:translate-x-1">
        <path d="M137 60H200" strokeDasharray="3 5" className="stroke-muted" />
        <path d="M191 53l9 7-9 7" />
      </g>
      <circle cx="291" cy="35" r="13" className="fill-panel stroke-ink dark:stroke-ink-soft" />
      <path d="m285 35 4 4 8-9" strokeWidth="2" />
    </svg>
  );
}

/** The exported README becomes an issue with steps and a failure report. */
export function IssueArt() {
  return (
    <svg {...frame}>
      <g transform="rotate(-9 88 64)" className="stroke-muted">
        <path d="M53 21h48l21 21v60q0 6-6 6H53q-6 0-6-6V27q0-6 6-6Z" className="fill-surface" />
        <path d="M101 21v21h21M61 55h34M61 67h46M61 79h39M61 91h26" />
      </g>
      <path d="M133 65h32" strokeDasharray="3 5" className="stroke-muted" />
      <path d="m157 59 8 6-8 6" />
      <g className="transition-transform duration-300 motion-safe:group-hover:-translate-y-1">
        <rect x="183" y="20" width="119" height="88" rx="8" className="fill-panel" />
        <circle cx="204" cy="41" r="10" className="fill-accent stroke-none" />
        <circle cx="204" cy="41" r="3.5" className="fill-on-accent stroke-none" />
        <path d="M224 41h55" strokeWidth="3" />
        <path d="M183 61h119M199 76h87M199 88h59" className="stroke-muted" />
      </g>
    </svg>
  );
}

/** Two tools exposed through one local Repro server. */
export function ServerArt() {
  return (
    <svg {...frame}>
      <path d="M87 64H129C155 64 138 36 168 36H198M129 64C155 64 138 92 168 92H198" className="stroke-muted" />
      <rect x="31" y="35" width="58" height="58" rx="14" className="fill-accent stroke-none" />
      <svg x="42" y="46" width="36" height="36" viewBox="0 0 36 36">
        <MagnifierBugIcon size={36} className="text-on-accent" />
      </svg>
      {["repro_scan", "repro_reduce"].map((name, index) => (
        <g key={name} transform={`translate(184 ${36 + 56 * index})`}>
          <rect x="0" y="-18" width="130" height="36" rx="8" className="fill-panel stroke-border-strong" />
          <circle r="4" className="fill-accent stroke-none" />
          <text x="65" y="4" textAnchor="middle" className="fill-ink-soft stroke-none font-mono text-[12px]">{name}</text>
        </g>
      ))}
      <circle cx="115" cy="64" r="4" className="fill-accent stroke-none transition-transform duration-300 motion-safe:group-hover:translate-x-3" />
    </svg>
  );
}
