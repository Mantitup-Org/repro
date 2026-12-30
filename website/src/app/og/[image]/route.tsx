import { readFileSync } from "node:fs";
import { join } from "node:path";
import { ImageResponse } from "next/og";

import { pageAt, previewImage, publicPages } from "@/lib/pages";

export const dynamic = "force-static";
export const dynamicParams = false;

const pages = new Map(publicPages.filter(({ path }) => path !== "/").map((page) => [previewImage(page).slice("/og/".length), page.path]));

export const generateStaticParams = () => [...pages.keys()].map((image) => ({ image }));

const font = (file: string) => readFileSync(join(process.cwd(), "src/assets/fonts", file));
const fonts = [
  { name: "Poppins", data: font("poppins-600.woff"), weight: 600 as const },
  { name: "Manrope", data: font("manrope-600.woff"), weight: 600 as const },
  { name: "Manrope", data: font("manrope-800.woff"), weight: 800 as const },
];

// The light theme and the sketches of the site. The image renderer reads neither CSS variables nor classes.
const color = { canvas: "#f8f8f9", dot: "#dcdce0", panel: "#ffffff", ink: "#17171a", muted: "#5d5d66", accent: "#f5a100", accentInk: "#8a5300", accentSoft: "#fff4d9" };
const stroke = { fill: "none", stroke: color.ink, strokeWidth: 2, strokeLinecap: "round", strokeLinejoin: "round" } as const;

function Bug() {
  return (
    <svg {...stroke} viewBox="0 0 218 133" width="300" height="183">
      <path d="M73 85c27 24 76 5 75-25-1-25-36-19-33 9 4 36 78 19 87 57" stroke={color.muted} strokeWidth="1.7" strokeDasharray="4 7" />
      <g transform="translate(49 60) rotate(-38)" strokeWidth="2.5">
        <path d="M-8-19q-4-10-14-12M8-19q4-10 14-12M-17-2l-13-4-3-9M17-2l13-4 3-9M-17 8l-13 5M17 8l13 5M-13 17l-10 7v9M13 17l10 7v9" />
        <path d="M-13-8a13 13 0 0 1 26 0" fill={color.panel} />
        <path d="M-20 3q0-15 20-15T20 3v3a20 20 0 0 1-40 0Z" fill={color.accent} />
        <path d="M-19 0h38M0 0v25" />
        <path d="M-11 5v1m22-1v1M-9 14v1m18-1v1" strokeWidth="3.5" />
      </g>
      <path d="m10 54-6-1m10-11-7-6m18-2-2-8" stroke={color.accent} strokeWidth="3" />
    </svg>
  );
}

function Shell() {
  return (
    <svg {...stroke} viewBox="0 0 148 115" width="250" height="194">
      <g transform="rotate(-13 74 58)">
        <rect x="27" y="26" width="98" height="72" rx="9" fill={color.accent} />
        <rect x="22" y="20" width="98" height="72" rx="9" fill={color.panel} />
        <path d="M22 39h98" />
        <path d="M33 30h.1m8 0h.1m8 0h.1" strokeWidth="4" />
        <path d="m38 54 11 10-11 10M57 74h19" strokeWidth="3.5" />
      </g>
      <path d="m17 26-8-5m17-3-3-10m15 5 2-7" />
    </svg>
  );
}

function Lens() {
  return (
    <svg {...stroke} viewBox="0 0 150 144" width="220" height="211">
      <g transform="rotate(-10 75 72)">
        <path d="m83 83 23 23" strokeWidth="12" />
        <path d="m83 83 23 23" stroke={color.panel} strokeWidth="8" />
        <path d="m98 109 14-14 26 26a10 10 0 0 1-14 14Z" fill={color.accent} />
        <circle cx="58" cy="56" r="41" fill={color.panel} />
        <circle cx="58" cy="56" r="34" fill={color.accentSoft} />
        <path d="M43 35q-6 3-9 11" strokeWidth="3" stroke={color.accent} />
        <path d="M51 40q-6 0-6 6v5q0 5-6 5 6 0 6 5v5q0 6 6 6m14-32q6 0 6 6v5q0 5 6 5-6 0-6 5v5q0 6-6 6" strokeWidth="2.7" />
      </g>
      <path d="m97 28 6-11m4 20 14-3M11 86l-5 4" />
    </svg>
  );
}

const sketches: Record<string, typeof Bug> = { Docs: Shell, Install: Shell, Guide: Bug, Guides: Bug };

/** The picture shown with a link to a page, drawn once for each page at build time. */
export async function GET(_: Request, { params }: { params: Promise<{ image: string }> }) {
  const { title, section } = pageAt(pages.get((await params).image)!);
  const Sketch = sketches[section] ?? Lens;
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%", height: "100%", display: "flex", flexDirection: "column", justifyContent: "space-between",
          padding: "64px 72px", color: color.ink, backgroundColor: color.canvas, fontFamily: "Manrope", fontWeight: 600,
          backgroundImage: `radial-gradient(circle at 2px 2px, ${color.dot} 1.5px, transparent 0)`, backgroundSize: "28px 28px",
        }}
      >
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", height: 190 }}>
          <div style={{ display: "flex", alignItems: "flex-end" }}>
            <span style={{ fontSize: 68, lineHeight: 1, fontWeight: 800, letterSpacing: "-0.05em" }}>repro</span>
            <span style={{ width: 13, height: 13, marginLeft: 6, marginBottom: 12, backgroundColor: color.accent }} />
          </div>
          <Sketch />
        </div>
        <div style={{ display: "flex", flexDirection: "column" }}>
          <span style={{ fontSize: 28, color: color.accentInk }}>{section}</span>
          <span style={{ marginTop: 14, maxWidth: 1000, fontFamily: "Poppins", fontSize: title.length > 44 ? 62 : 70, lineHeight: 1.14, letterSpacing: "-0.035em" }}>
            {title}
          </span>
          <svg viewBox="0 0 300 14" width="300" height="14" style={{ marginTop: 14 }}>
            <path d="M3 9C80 2 190 2 297 6M120 12c50-4 100-4 150-2" fill="none" stroke={color.accent} strokeWidth="4" strokeLinecap="round" />
          </svg>
        </div>
        <div style={{ display: "flex", fontSize: 27, color: color.muted }}>
          <span>Open source</span>
          <span style={{ margin: "0 14px", color: color.accent }}>·</span>
          <span>JavaScript, TypeScript &amp; Python</span>
        </div>
      </div>
    ),
    { width: 1200, height: 630, fonts },
  );
}
