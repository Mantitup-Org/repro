import { BugIcon } from "@solar-icons/react/linear";

/** Each sheet represents one file. The same bug survives in the smaller stack. */
export function FileStack({ files, reduced }: { files: number; reduced: boolean }) {
  const step = files > 1 ? Math.min(8, 30 / (files - 1)) : 0;
  const offset = ((files - 1) * step) / 2;
  const lines = reduced ? [48, 36, 54, 32, 42] : [48, 64, 40, 52, 30, 46, 60, 36, 48, 26];

  return (
    <svg
      data-sketch
      viewBox="0 0 154 166"
      fill="none"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
      className="w-full max-w-[154px] overflow-visible"
    >
      {Array.from({ length: files }, (_, i) => (
        <rect
          key={i}
          x={27 + offset - step * i}
          y={25 - offset + step * i}
          width="96"
          height="116"
          rx="7"
          className={i === files - 1 ? "fill-panel stroke-ink-soft" : "fill-surface stroke-border-strong"}
        />
      ))}
      <g transform={`translate(${27 - offset} ${25 + offset})`}>
        {lines.map((width, i) => {
          const indent = i % 4 === 0 ? 0 : 8;
          return (
            <path
              key={i}
              d={`M${14 + indent} ${17 + i * 9}h${width}`}
              strokeWidth="3"
              className={i === 2 || i === 3 ? "stroke-accent" : "stroke-subtle"}
            />
          );
        })}
        <g transform="translate(94 40)">
          <circle r="20" className="fill-accent stroke-on-accent" />
          <svg x="-12" y="-12" width="24" height="24" viewBox="0 0 24 24">
            <BugIcon size={24} className="text-on-accent" />
          </svg>
        </g>
      </g>
    </svg>
  );
}
