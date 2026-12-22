import { words } from "@/data/ui";
import type { Unit } from "@/types/copy";

/** Fill the {names} in a piece of copy, for example "Step {step} of {total}". */
export function fill(template: string, values: Record<string, string | number>) {
  return template.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in values ? String(values[name]) : match,
  );
}

/** For example "1 file" or "3 files". */
export function count(n: number, [one, many]: Unit) {
  return `${n} ${n === 1 ? one : many}`;
}

/** For example "about 25 seconds". */
export function formatTime(seconds: number) {
  return fill(words.time, { seconds });
}

/** How much smaller, in whole percent. */
export function reduction(before: number, after: number) {
  return Math.round((1 - after / before) * 100);
}
