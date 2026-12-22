import Link from "next/link";
import { Fragment } from "react";

import type { Copy } from "@/types/copy";

/** `code` or [label](href), in the order they appear. */
const pattern = /(`[^`]+`|\[[^\]]+\]\([^)]+\))/;

/**
 * Copy from the data files. Words in backticks are drawn as code and
 * [label](href) as a link.
 */
export function RichText({ text }: { text: Copy }) {
  return (
    <>
      {text.split(pattern).map((part, index) => {
        if (part.length > 2 && part.startsWith("`") && part.endsWith("`")) {
          return (
            <code key={index} className="font-mono text-[0.92em] text-ink">
              {part.slice(1, -1)}
            </code>
          );
        }
        const link = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(part);
        if (link) {
          return (
            <Link key={index} href={link[2]} className="text-ink underline underline-offset-4 hover:text-accent-ink">
              {link[1]}
            </Link>
          );
        }
        return <Fragment key={index}>{part}</Fragment>;
      })}
    </>
  );
}
