import { readFileSync } from "node:fs";
import { join } from "node:path";

export const dynamic = "force-static";

/**
 * `npm/repro/browser.mjs` as a script that starts by itself, for sites
 * without a bundler:
 *
 *   <script async src="https://repro.mantitup.tech/catch.js" data-key="rpb_..."></script>
 */
export function GET() {
  const source = readFileSync(join(process.cwd(), "../npm/repro/browser.mjs"), "utf8");
  const body = source.replace(/^export function/gm, "function");
  return new Response(
    `${body.slice(0, body.indexOf("\nconst STEPS"))}
(() => {
const { currentScript } = document;
${body.slice(body.indexOf("\nconst STEPS"))}
window.repro = { report };
const { key, hidePaths } = currentScript.dataset;
watch({ key, url: new URL(currentScript.src).origin, hidePaths: hidePaths?.split(",") });
})();
`,
    { headers: { "Content-Type": "text/javascript; charset=utf-8" } },
  );
}
