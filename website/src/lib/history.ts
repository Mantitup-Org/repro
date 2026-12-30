import { execFileSync } from "node:child_process";

type Dates = { created: string; modified: string };
let history: Map<string, Dates> | undefined;

const git = (...args: string[]) =>
  execFileSync("git", args, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "ignore"] });

/** When each file of the website was first and last committed. Empty without a full Git history, as in CI. */
function read() {
  const files = new Map<string, Dates>();
  try {
    if (git("rev-parse", "--is-shallow-repository").trim() !== "false") return files;
    let date = "";
    // Newest first. A line that starts with @ is a commit's date, the others are its files.
    for (const line of git("log", "--format=@%cI", "--name-only", "--relative", "--", "src").split("\n")) {
      if (line.startsWith("@")) date = line.slice(1);
      else if (line) files.set(line, { created: date, modified: files.get(line)?.modified ?? date });
    }
  } catch {
    // Not a Git checkout: pages are built without dates, never with a wrong one.
  }
  return files;
}

/** The dates of a page made from these files, or of every file under a path that ends with a slash. */
export function datesOf(sources: string[]): Dates | undefined {
  history ??= read();
  const dates = [...history]
    .filter(([file]) => sources.some((source) => (source.endsWith("/") ? file.startsWith(source) : file === source)))
    .map(([, value]) => value);
  if (!dates.length) return;
  const by = (a: string, b: string) => Date.parse(a) - Date.parse(b);
  return {
    created: dates.map((value) => value.created).sort(by)[0],
    modified: dates.map((value) => value.modified).sort(by).at(-1)!,
  };
}
