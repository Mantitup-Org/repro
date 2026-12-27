import { ArrowRightIcon, CheckIcon, FolderCodeIcon } from "@solar-icons/react/linear";

import type { workspaceTools } from "@/data/workspace";

type Slug = (typeof workspaceTools)[number]["slug"];

const icons = {
  playground: <>
    <rect x="3" y="4" width="25" height="23" rx="4" className="fill-panel" />
    <path d="M3 11h25M8 8h.1m4 0h.1M10 16l-3 3 3 3" />
    <path d="m15 26 1-5L27 10l4 4-11 11Z" className="fill-accent" />
  </>,
  "time-machine": <>
    <path d="M3 12a13 13 0 1 1 1 12M3 5v8h8" />
    <circle cx="17" cy="16" r="9" className="fill-accent" />
    <path d="M17 11v6l4 2" className="stroke-on-accent" />
  </>,
  "environment-matrix": <>
    <rect x="2" y="5" width="19" height="15" rx="2" className="fill-panel" />
    <path d="M11 20v5m-5 0h10M6 10l3 3-3 3" />
    <rect x="14" y="13" width="16" height="13" rx="2" className="fill-accent" />
    <path d="M12 27h19" />
  </>,
  "github-actions": <>
    <path d="M8 16h6q3 0 3-4V9q0-3 4-3h5M14 16q3 0 3 4v3q0 3 4 3h5" />
    <circle cx="8" cy="16" r="7" className="fill-accent" />
    <path d="M6.5 13v6l4-3Z" className="fill-on-accent stroke-on-accent" />
    <circle cx="26" cy="6" r="4" className="fill-panel" />
    <circle cx="26" cy="26" r="4" className="fill-panel" />
  </>,
  "production-errors": <>
    <path d="M13 6q3-5 6 0l11 19q1 3-3 3H5q-4 0-3-3Z" className="fill-accent" />
    <path d="M16 12v6m0 4v.3" strokeWidth="2.6" className="stroke-on-accent" />
  </>,
};

export function WorkspaceIcon({ slug }: { slug: Slug }) {
  return (
    <svg aria-hidden data-sketch viewBox="0 0 32 32" className="size-8 text-ink-soft" fill="none"
      stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round" strokeLinecap="round">
      {icons[slug]}
    </svg>
  );
}

type ExampleProps = { python: boolean };

function Playground({ python }: ExampleProps) {
  return (
    <fieldset className="group min-w-0">
      <legend className="sr-only">Compare the original code and the fix</legend>
      <div className="flex items-center justify-between gap-2">
        <span className="flex items-center gap-2 font-mono"><FolderCodeIcon size={17} aria-hidden />{python ? "cart.py" : "cart.ts"}</span>
        <div className="flex rounded-full border border-border-strong bg-panel p-0.5">
          {["Before", "After"].map((label) => (
            <label key={label} className="cursor-pointer rounded-full px-3 py-1 text-code text-muted has-checked:bg-accent-soft has-checked:text-accent-ink has-focus-visible:outline-2">
              <input type="radio" name="cart-example" value={label} defaultChecked={label === "Before"} className="sr-only" />
              {label}
            </label>
          ))}
        </div>
      </div>
      <div className="my-4 border-y border-border-strong py-4 font-mono leading-7">
        {python ? (
          <code>
            cents = 2399<br />
            discount = <span className="underline decoration-danger decoration-wavy underline-offset-4 group-has-[input[value=After]:checked]:hidden">cents // 10</span>
            <span className="hidden text-success group-has-[input[value=After]:checked]:inline">round(cents / 10)</span><br />
            <span className="text-accent-ink">assert</span> discount == 240
          </code>
        ) : <code>
          <span className="text-accent-ink">const</span> sum = 240<br />
          <span className="text-accent-ink">const</span> total: number ={" "}
          <span className="underline decoration-danger decoration-wavy underline-offset-4 group-has-[input[value=After]:checked]:hidden">formatMoney(sum)</span>
          <span className="hidden text-success group-has-[input[value=After]:checked]:inline">sum</span>
        </code>}
      </div>
      <p className="flex items-center gap-2 text-danger group-has-[input[value=After]:checked]:hidden">
        {python ? "AssertionError · Expected 240, got 239." : "TS2322 · Expected a number, got a string."}
      </p>
      <p className="hidden items-center gap-2 text-success group-has-[input[value=After]:checked]:flex">
        <CheckIcon size={18} aria-hidden /> {python ? "Assertion passed" : "Type check passed"}
      </p>
    </fieldset>
  );
}

function Changes({ python }: ExampleProps) {
  const ext = python ? "py" : "ts";
  return (
    <>
      <div className="flex items-center gap-3 font-mono">
        cart-v1 <ArrowRightIcon size={17} aria-hidden /> cart-v2
        <span className="ml-auto font-sans text-muted">2 files changed</span>
      </div>
      <ul className="mt-3 divide-y divide-border-strong border-y border-border-strong">
        {[[`cart.${ext}`, "Edited"], [`money.${ext}`, "Added"]].map(([file, status]) => (
          <li key={file} className="flex items-center gap-2 py-3">
            <FolderCodeIcon size={18} aria-hidden />
            <code><span className="text-muted">src/</span>{file}</code>
            <span className={`ml-auto ${status === "Edited" ? "text-accent-ink" : "text-success"}`}>{status}</span>
          </li>
        ))}
      </ul>
    </>
  );
}

function Matrix({ python }: ExampleProps) {
  return (
    <table className="w-full text-left">
      <caption className="mb-4 text-left font-mono">{python ? "AssertionError · cart.py" : "TS2322 · TypeScript 5.9.3"}</caption>
      <thead className="text-muted">
        <tr>{["Environment", python ? "Python" : "Node.js", "Result"].map((label) => (
          <th key={label} className="pb-2 font-normal last:text-right">{label}</th>
        ))}</tr>
      </thead>
      <tbody>
        {(python ? ["3.11", "3.14"] : ["24", "26"]).map((version) => (
          <tr key={version} className="border-t border-border-strong">
            <td className="py-3">Windows x64</td>
            <td className="font-mono">{version}</td>
            <td className="text-right text-accent-ink">Reproduced</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function Workflow({ python }: ExampleProps) {
  return (
    <div className="text-center">
      <p className="flex items-center justify-center gap-2 font-mono">
        <span className="size-2 rounded-full bg-accent" /> Monday · 06:17 UTC
      </p>
      <svg aria-hidden viewBox="0 0 300 36" className="w-full stroke-subtle" fill="none">
        <path d="M150 2v32m0-32v6q0 10-10 10H60q-10 0-10 10v6m100-32v6q0 10 10 10h80q10 0 10 10v6" />
      </svg>
      <ul className="grid grid-cols-3">
        {["Linux", "Windows", "macOS"].map((os) => (
          <li key={os} className="grid justify-items-center gap-1">
            <span className="grid size-7 place-items-center rounded-full border border-accent bg-accent-soft text-accent-ink"><CheckIcon size={17} aria-hidden /></span>
            <span className="text-label">{os}</span>
            <span className="font-mono text-code text-muted">{python ? "Python 3.11 & 3.14" : "Node 24 & 26"}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function Matches({ python }: ExampleProps) {
  return (
    <>
      <p className="mb-2 text-muted">{python ? "Python" : "Node.js"} crash</p>
      {python ? (
        <code><span className="text-danger">AttributeError</span>: 'NoneType' object has no attribute 'percent'</code>
      ) : (
        <code><span className="text-danger">TypeError</span>: cart.add is not a function</code>
      )}
      <div className="flex items-end gap-3">
        <svg aria-hidden viewBox="0 0 40 54" className="ml-3 w-10 stroke-muted" fill="none" strokeWidth="1.5">
          <path d="M3 4q0 38 33 38" strokeDasharray="3 4" />
          <path d="m28 35 9 7-10 5" />
        </svg>
        <div className="flex items-center gap-2 font-mono"><FolderCodeIcon size={20} aria-hidden className="text-accent-ink" />{python ? "bookings-repro" : "cart-runtime-repro"}</div>
      </div>
      <p className="ml-16 mt-1 text-muted">Matching error message</p>
    </>
  );
}

const previews = {
  playground: Playground,
  "time-machine": Changes,
  "environment-matrix": Matrix,
  "github-actions": Workflow,
  "production-errors": Matches,
};

export function WorkspaceExample({ slug, title, python }: ExampleProps & { slug: Slug; title: string }) {
  const Preview = previews[slug];
  return (
    <figure aria-label={`${title} example`} className="relative min-w-0 pt-6 text-body-sm md:py-10">
      <div aria-hidden className="absolute -inset-x-4 inset-y-0 bg-[radial-gradient(var(--color-border-strong)_1px,transparent_1px)] bg-[size:14px_14px] opacity-60 [mask-image:linear-gradient(transparent,black_10%,transparent_25%,transparent_75%,black_90%,transparent)]" />
      <div className="relative mx-auto max-w-[420px]">
        <Preview python={python} />
      </div>
    </figure>
  );
}
