/** The two names in the gallery example that TypeScript can't match. */
export function ImportMismatch() {
  return (
    <svg data-sketch viewBox="0 0 320 128" fill="none" stroke="currentColor" strokeWidth="2"
      strokeLinecap="round" strokeLinejoin="round" className="mx-auto w-full max-w-[300px] text-ink-soft" aria-hidden>
      {[-1, 1].map((side) => (
        <g key={side} transform={`translate(${160 + side * 101} 61) rotate(${side * 7})`}>
          <path d="M-32-42h46l20 20v66h-66Z" className="fill-accent" transform="translate(4 4)" />
          <path d="M-32-42h46l20 20v66h-66Z" className="fill-panel" />
          <path d="M14-42v20h20M-19-23h14m-14 10H6" />
          <path d="m-11 4-9 9 9 9m23-18 9 9-9 9M5 1l-8 24" strokeWidth="2.5" />
        </g>
      ))}
      <path d="M104 61h37m38 0h39" strokeDasharray="4 6" />
      <path d="m209 53 9 8-9 8M19 29l-8-5m291 70 9 7" />
      <path d="m152 53 16 16m0-16-16 16" strokeWidth="4" className="stroke-danger" />
      <path d="M160 33V21m-13 17-6-8m32 8 6-8" />
    </svg>
  );
}
