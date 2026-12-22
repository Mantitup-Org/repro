/**
 * Text written in the data files. Words in backticks, such as `repro scan`,
 * are drawn as code. Words in braces, such as {lines}, are filled in by the
 * component with `fill` from `@/lib/format`.
 */
export type Copy = string;

/** The eyebrow, heading and introduction at the top of a section or page. */
export interface SectionCopy {
  eyebrow: Copy;
  title: Copy;
  intro: Copy;
}

/** A page's own heading, plus what search engines and tabs show. */
export interface PageCopy extends SectionCopy {
  meta: { title: string; description: string };
}

export interface LinkCopy {
  label: Copy;
  href: string;
}

/** A word in its singular and plural form, such as ["file", "files"]. */
export type Unit = readonly [one: string, many: string];
