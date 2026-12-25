"use client";

import { ArrowRightUpIcon, CheckIcon, CodeFileIcon, DangerTriangleIcon, LayersIcon } from "@solar-icons/react/linear";
import { useState, type ReactNode } from "react";

import { CopyButton } from "@/components/ui/copy-button";
import { GitHubIcon } from "@/components/ui/github-icon";
import { reductions } from "@/data/case-study";
import { labCommits } from "@/data/lab-commits";
import { cn } from "@/lib/cn";
import run from "../../../public/bug-lab-results.json";

const repo = "https://github.com/Mantitup-Org/repro-bug-lab";
const revision = "9d9eb86aee3a507a21b291b1c0627a87fe8d5ca7";

function LabLink({ to = "", children }: { to?: string; children: ReactNode }) {
  return (
    <a
      href={repo + to}
      target="_blank"
      rel="noreferrer"
      className="inline-flex items-center gap-1.5 text-ink transition-colors hover:text-accent-ink hover:underline underline-offset-4"
    >
      {children}
      <ArrowRightUpIcon size={14} aria-hidden />
    </a>
  );
}

const groups = ["Builds", "Scripts", "Tests", "TypeScript"].map((name) => ({
  name,
  bugs: labCommits.filter((bug) => bug.group === name),
}));

type LabBug = (typeof labCommits)[number];

function Connection({ interrupted = false }: { interrupted?: boolean }) {
  return (
    <span aria-hidden className={cn(
      "absolute top-[calc(50%+1.25rem)] left-5 h-[calc(100%-1.25rem)] border-l sm:top-[22px] sm:left-[calc(50%+1.75rem)] sm:h-0 sm:w-[calc(100%-3.5rem)] sm:border-t sm:border-l-0",
      interrupted ? "border-dashed border-accent-ink" : "border-muted",
    )}>
      {interrupted ? (
        <svg
          viewBox="0 0 20 20"
          className="absolute top-1/2 -left-[0.5px] size-5 -translate-x-1/2 -translate-y-1/2 bg-panel text-accent-ink sm:-top-[0.5px] sm:left-1/2"
        >
          <path d="M6.5 6.5L13.5 13.5M13.5 6.5L6.5 13.5" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
        </svg>
      ) : (
        <span className="absolute bottom-0 left-0 size-1.5 -translate-x-1/2 rotate-45 border-r border-b border-muted sm:right-0 sm:bottom-auto sm:left-auto sm:-translate-y-1/2 sm:translate-x-0 sm:-rotate-45" />
      )}
    </span>
  );
}

function traceCheck({ check, group }: LabBug) {
  const target = check.split('"')[1];
  switch (group) {
    case "Tests": return `Repro reruns “${target}” to find the first commit where that test fails.`;
    case "TypeScript": return `Repro checks each candidate for ${check.split(" ")[1]} to find when the compiler first reports it.`;
    case "Scripts": return `Repro runs ${target.split("/").pop()} at candidate commits and checks for the same crash.`;
    default: return `Repro repeats the ${target.includes("vite") ? "Vite" : "Next.js"} build to find the first commit with this build error.`;
  }
}

function Workflow({ bug }: { bug: LabBug }) {
  const [broken, setBroken] = useState(true);
  const steps = [
    { icon: CodeFileIcon, label: "Source", text: bug.path.split("/").pop() },
    { icon: LayersIcon, label: bug.consumer, text: broken ? bug.failure : bug.working },
    { icon: broken ? DangerTriangleIcon : CheckIcon, label: broken ? "Failure" : "Result", text: broken ? bug.impact : bug.success },
  ];

  return (
    <div>
      <div className="flex flex-col items-start gap-3 sm:flex-row sm:items-center sm:justify-between">
        <h3 className="text-[21px] leading-snug sm:text-headline-mobile">{bug.title}</h3>
        <div role="group" aria-label="Workflow state" className="flex shrink-0 rounded-full border border-border-strong bg-panel p-0.5">
          {["Working", "Broken"].map((label, index) => (
            <button key={label} type="button" aria-pressed={broken === Boolean(index)}
              onClick={() => setBroken(Boolean(index))}
              className={cn("rounded-full px-3 py-1.5 text-label", broken === Boolean(index) ? "bg-surface-strong text-ink" : "text-muted hover:text-ink")}>
              {label}
            </button>
          ))}
        </div>
      </div>
      <ol aria-live="polite" aria-label={broken ? "Broken workflow" : "Working workflow"}
        className="my-5 grid gap-0 bg-[radial-gradient(var(--color-border)_0.7px,transparent_0.8px)] bg-size-[14px_14px] py-4 sm:grid-cols-3 sm:gap-0 sm:py-6">
        {steps.map(({ icon: Icon, label, text }, index) => (
          <li key={index} className="relative flex min-h-24 min-w-0 items-center gap-3 py-3 sm:min-h-36 sm:flex-col sm:px-2 sm:py-0 sm:text-center">
            <span className={cn("grid size-10 shrink-0 place-items-center rounded-full border sm:size-11",
              index === 2 && broken ? "border-accent bg-accent-soft text-accent-ink" : "border-border-strong bg-panel text-ink-soft")}>
              <Icon size={21} aria-hidden />
            </span>
            <div className="min-w-0 [overflow-wrap:anywhere]">
              <p className="text-label-lg">{label}</p>
              <p className="mt-1 text-body-sm text-muted">{text}</p>
            </div>
            {index < 2 && <Connection interrupted={index === 1 && broken} />}
          </li>
        ))}
      </ol>
    </div>
  );
}

export function BugExplorer() {
  const [group, setGroup] = useState(groups[0]);
  const [bug, select] = useState(group.bugs[0]);
  const result = reductions.find((item) => item.commit === bug.commit);
  const replay = run.cases.find((item) => item.commit === bug.commit);
  const source = `/blob/${bug.commit}/${bug.path}${bug.path.endsWith(".mdx") ? "?plain=1" : ""}${bug.line ? "#L" + bug.line : ""}`;
  const command = `repro bisect . --good good --bad origin/bug/${bug.branch} ${bug.check}`;

  return (
    <div className="mt-8">
      <div className="mb-6 border-l-4 border-accent pl-4 text-body-sm text-muted">
        <h3 className="text-label-lg text-ink">Lab replay · {run.date} · {run.environment}</h3>
        <p className="mt-1 max-w-3xl">
          We checked each planted change against a working copy. {run.cases.filter(item => item.reproduced).length} of {run.cases.length} checks
          reproduced the expected failure. This counts failures we could trigger, separately from the commits Repro traced below.
        </p>
        <p className="mt-2 max-w-3xl">
          The explorer covers the 55 bisect commands. Two more scripts needed separate checks.
          The navigation script overflowed the stack and Repro’s two runs disagreed.
          Release notes worked with Chalk 4.1.2 and failed with 5.6.2.
        </p>
        <a className="mt-3 inline-block text-label text-ink underline underline-offset-4 hover:text-accent-ink"
          href="/bug-lab-results.json" download>Download all {run.cases.length} results (JSON)</a>
      </div>
      <div className="mb-5 grid grid-cols-2 gap-2 sm:flex sm:flex-wrap" role="group" aria-label="Failure type">
        {groups.map((item) => (
          <button key={item.name} type="button" aria-pressed={item === group}
            onClick={() => {
              if (item !== group) {
                setGroup(item);
                select(item.bugs[0]);
              }
            }}
            className={cn("flex items-center justify-center gap-2 rounded-full border px-3 py-2 text-label sm:px-5",
              item === group ? "border-accent bg-accent-soft text-accent-ink" : "border-border-strong bg-panel hover:border-muted")}>
            {item.name} <span className="font-mono text-code">{item.bugs.length}</span>
          </button>
        ))}
      </div>
      <div className="card-scale overflow-hidden rounded-xl border border-border-strong bg-panel">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border bg-surface px-4 py-4 text-label sm:px-6">
          <LabLink><GitHubIcon /> repro-bug-lab</LabLink>
          <div className="flex flex-wrap gap-x-5 gap-y-2 text-body-sm">
            <LabLink to="#try-it">Set up the lab</LabLink>
            <LabLink to="/blob/main/COMMANDS.md">All 55 bisect commands</LabLink>
          </div>
        </div>

        <div className="grid md:grid-cols-[14rem_minmax(0,1fr)] lg:grid-cols-[calc(17*var(--card-unit))_minmax(0,1fr)]">
          <div className="relative hidden border-r border-border bg-surface md:block">
            <div key={group.name} data-lenis-prevent role="group" aria-label="Files" className="absolute inset-0 overflow-y-auto p-3 [scrollbar-gutter:stable]">
              {group.bugs.map((item) => (
                <button key={item.commit} type="button" aria-pressed={item === bug} onClick={() => select(item)}
                  className={cn("mb-1 flex w-full items-start gap-2 rounded-lg px-3 py-3 text-left",
                    item === bug ? "bg-accent-soft text-accent-ink" : "text-ink-soft hover:bg-surface-strong")}>
                  <CodeFileIcon size={17} aria-hidden className="mt-0.5 shrink-0" />
                  <span className="min-w-0">
                    <span className="block text-label">{item.title}</span>
                    <span className="mt-1 block font-mono text-code [overflow-wrap:anywhere]">{item.path.split("/").pop()}</span>
                  </span>
                </button>
              ))}
            </div>
          </div>
          <label className="min-w-0 px-4 pt-4 text-label md:hidden">
            Choose a bug
            <select className="mt-2 block h-11 w-full rounded-lg border border-border-strong bg-surface px-2 text-body-sm text-ink"
              value={bug.commit} onChange={(event) => select(group.bugs[event.target.selectedIndex])}>
              {group.bugs.map((item) => <option key={item.commit} value={item.commit}>{item.title}</option>)}
            </select>
          </label>

          <article
            key={bug.commit}
            aria-label={bug.title}
            tabIndex={0}
            data-lenis-prevent
            className="h-[clamp(30rem,75svh,44rem)] min-w-0 overflow-y-auto p-4 [scrollbar-gutter:stable] focus-visible:-outline-offset-2 sm:p-6 lg:h-196 lg:p-8"
          >
            <Workflow bug={bug} />
            {replay && (
              <p className="mb-4 text-body-sm text-muted [overflow-wrap:anywhere]">
                <strong className="text-ink">{replay.reproduced ? "Reproduced" : "Inconclusive"}</strong>
                {" · "}{replay.observed}
              </p>
            )}
            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-border pt-4 font-mono text-code">
              <span className="text-muted [overflow-wrap:anywhere]">{bug.path}</span>
              <LabLink to={source}>{bug.line ? `View line ${bug.line}` : "View file"}</LabLink>
            </div>
            <div className="mt-3 mb-5 font-mono text-[13px] leading-relaxed [overflow-wrap:anywhere]">
              {bug.previous && <div className="flex gap-3 rounded-t-md bg-surface px-3 py-2 text-muted">
                <span>−</span><code className="min-w-0 whitespace-pre-wrap">{bug.previous}</code>
              </div>}
              {bug.broken && <div className="flex gap-3 rounded-b-md bg-accent-soft px-3 py-2 text-accent-ink">
                <span>+</span><code className="min-w-0 whitespace-pre-wrap">{bug.broken}</code>
              </div>}
              {result && <p className="mt-3 text-ink-soft"><strong>Original error </strong>{result.error}</p>}
            </div>

            <div className="flex flex-wrap items-baseline justify-between gap-2 border-t border-border pt-5">
              <h4 className="text-label-lg">First failing commit</h4>
              <span className="font-mono text-code">
                <LabLink to={`/commit/${bug.commit}`}>{bug.commit.slice(0, 7)}</LabLink>
              </span>
            </div>
            <p className="mt-1 text-body-sm text-muted">{traceCheck(bug)}</p>
            <div className="mt-3 flex items-start gap-3 rounded-lg bg-terminal p-3 text-terminal-text">
              <code className="min-w-0 flex-1 select-all py-1 text-[13px] leading-relaxed [overflow-wrap:anywhere]">{command}</code>
              <CopyButton key={command} text={command} tone="dark" />
            </div>

            {result && (
              <>
                <div className="mt-6 flex flex-wrap items-baseline justify-between gap-2">
                  <h4 className="text-label-lg">Same failure, less code</h4>
                  <span className="text-label">
                    <LabLink to={`/tree/${revision}/reductions/single/${result.report}`}>Reduced files and report</LabLink>
                  </span>
                </div>
                <p className="mt-2 text-body-sm text-ink-soft">
                  <code>repro reduce</code> cut {result.before.lines.toLocaleString("en-US")} lines across {result.before.files} files to{" "}
                  <strong className="text-accent-ink">{result.after.lines} lines in {result.after.files} files</strong>.
                  {" "}Both verification runs reproduced the same error with the original dependencies.
                </p>
              </>
            )}
          </article>
        </div>
      </div>
    </div>
  );
}
