import type { MDXComponents } from "mdx/types";

import { mdxComponents } from "@/components/mdx/mdx-components";

// @next/mdx looks for this file. The components live in src/components/mdx.
export function useMDXComponents(components: MDXComponents): MDXComponents {
  return { ...mdxComponents, ...components };
}
