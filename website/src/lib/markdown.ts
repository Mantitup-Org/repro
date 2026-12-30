import { site } from "@/config/site";

const names: Record<string, string> = { js: "JavaScript and TypeScript", python: "Python" };

/** The value of a `{"..."}` or `{'...'}` prop. */
const unquote = (literal: string) =>
  literal.replace(/\\(.)/g, (_, char: string) => (char === "n" ? "\n" : char));

/** An MDX page as plain Markdown: the components of `mdx-components.tsx` become text. */
export function markdownOf(mdx: string): string {
  const text = mdx
    .replace(/\r\n/g, "\n")
    .replace(/<Example\b([\s\S]*?)\/>/g, (_, props: string) => {
      const code = /(js|python)=\{(["'`])((?:\\.|(?!\2)[\s\S])*)\2\}/g;
      // The code itself can contain the word, so look only at the other props.
      const source = /\ssource\b/.test(props.replace(code, ""));
      return [...props.matchAll(code)]
        .map(([, language, , text]) => `${names[language]}:\n\n\`\`\`${source ? language : "sh"}\n${unquote(text)}\n\`\`\``)
        .join("\n\n");
    })
    .replace(/<ForLanguage lang="(js|python)">([\s\S]*?)<\/ForLanguage>/g, (_, language: string, body: string) =>
      `(For ${names[language]})\n\n${body.trim()}`)
    .replace(/<Callout\b([^>]*)>([\s\S]*?)<\/Callout>/g, (_, props: string, body: string) => {
      const title = props.match(/title="([^"]*)"/)?.[1];
      const lines = body.trim().split("\n").map((line) => `> ${line.trim()}`.trimEnd());
      return [...(title ? [`> **${title}**`, ">"] : []), ...lines].join("\n");
    })
    .replace(/<h([2-4])[^>]*>([\s\S]*?)<\/h\1>/g, (_, level: string, title: string) =>
      `${"#".repeat(Number(level))} ${title.trim().replace(/\s+/g, " ")}`)
    .replace(/<Command command="([^"]*)" \/>/g, "```sh\n$1\n```")
    .replace(/\]\((\/[^)]*)\)/g, (_, path: string) => `](${new URL(path, site.url)})`);
  // A new component must be added above, or it would reach readers as raw markup.
  const left = text.replace(/^(`{3,}).*\n[\s\S]*?^\1$/gm, "").replace(/`[^`]*`/g, "").match(/<\/?(?:[A-Z]\w*|h[1-6]\b)/);
  if (left) throw new Error(`markdownOf cannot convert ${left[0]}`);
  // One level down, under the title of the page. Not inside code, where # is a comment.
  let code = false;
  return text.trim().split("\n").map((line) => {
    if (line.startsWith("```")) code = !code;
    return !code && /^#+ /.test(line) ? `#${line}` : line;
  }).join("\n").replace(/\n{3,}/g, "\n\n");
}
