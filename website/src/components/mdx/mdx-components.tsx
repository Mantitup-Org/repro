import type { MDXComponents } from "mdx/types";
import Link from "next/link";
import { type ComponentPropsWithoutRef, isValidElement, type ReactNode } from "react";

import { Badge } from "@/components/ui/badge";
import { Callout } from "@/components/ui/callout";
import { CodeBlock } from "@/components/ui/code-block";
import { Command } from "@/components/ui/command";
import { Example, ForLanguage } from "./example";

/** A fenced code block arrives as `<pre><code class="language-sh">`. */
function Pre({ children }: { children?: ReactNode }) {
  if (!isValidElement<{ children?: unknown; className?: string }>(children)) {
    return <pre>{children}</pre>;
  }
  const { children: text, className } = children.props;
  const language = className?.replace(/^language-/, "");
  return <CodeBlock code={String(text ?? "").replace(/\n$/, "")} language={language} />;
}

/** Links inside the site use client-side navigation; others open a new tab. */
function Anchor({ href = "", children, ...props }: ComponentPropsWithoutRef<"a">) {
  if (href.startsWith("/") || href.startsWith("#")) {
    return (
      <Link href={href} {...props}>
        {children}
      </Link>
    );
  }
  return (
    <a href={href} target="_blank" rel="noreferrer" {...props}>
      {children}
    </a>
  );
}

/** Wide tables scroll instead of widening the page. */
function Table(props: ComponentPropsWithoutRef<"table">) {
  return (
    <div className="my-6 overflow-x-auto rounded-lg border border-border bg-panel">
      <table {...props} />
    </div>
  );
}

/** Everything MDX files can use. Components here need no import. */
export const mdxComponents: MDXComponents = {
  pre: Pre,
  a: Anchor,
  table: Table,
  Badge,
  Callout,
  Command,
  Example,
  ForLanguage,
};
