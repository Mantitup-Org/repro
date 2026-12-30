/** Check the actual static export after next build. No network or credentials needed. */
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";

const read = (file) => readFileSync("out/" + file, "utf8");
const urls = [...read("sitemap.xml").matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => new URL(m[1]));
const origin = urls.find((url) => url.pathname === "/")?.origin;
assert.ok(origin, "Missing sitemap root");
assert.ok(read("robots.txt").includes("Sitemap: " + origin + "/sitemap.xml"), "Wrong sitemap in robots");
const paths = new Set(urls.map((url) => url.pathname));
assert.equal(paths.size, urls.length, "Duplicate URL in sitemap");
assert.ok(!paths.has("/docs/introduction"), "Use the canonical docs URL");
for (const section of ["docs", "guides"]) {
  for (const file of readdirSync("src/content/" + section)) {
    if (!file.endsWith(".mdx")) continue;
    const path = "/" + section + "/" + file.slice(0, -4);
    assert.ok(paths.has(path === "/docs/introduction" ? "/docs" : path), path + " missing from sitemap");
  }
}
const external = new Set(["/privacy", "/terms", "/payment-policy"]);
const index = read("llms.txt");
const full = read("llms-full.txt");
const titles = new Set();
const descriptions = new Set();
const links = new Map();

// Limit matching to tags from the static HTML, excluding serialized React data.
function attribute(html, selector, name) {
  return html.match(new RegExp("<(?:meta|link)\\b(?=[^>]* " + selector + ")[^>]* " + name + '="([^"]*)"'))?.[1];
}

for (const url of urls) {
  const path = url.pathname;
  assert.equal(url.href, origin + path, path + " should use the site origin without query strings");
  if (external.has(path)) continue;
  const html = read(path === "/" ? "index.html" : path.slice(1) + ".html");
  const page = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, "");
  const canonical = attribute(page, 'rel="canonical"', "href");
  assert.ok(canonical && new URL(canonical).href === url.href, path + " canonical");
  assert.doesNotMatch(attribute(page, 'name="robots"', "content") ?? "", /\b(noindex|none)\b/i, path);
  assert.equal(page.match(/<h1\b/g)?.length, 1, path + " needs one main heading");
  const title = page.match(/<title>([^<]+)<\/title>/)?.[1]?.trim();
  const description = attribute(page, 'name="description"', "content")?.trim();
  assert.ok(title && !titles.has(title), path + " missing or duplicate title");
  assert.ok(description && !descriptions.has(description), path + " missing or duplicate description");
  titles.add(title);
  descriptions.add(description);
  const preview = new URL(attribute(page, 'property="og:image"', "content"));
  assert.equal(preview.origin, origin, path + " preview origin");
  assert.ok(statSync("out" + preview.pathname).size > 0, path + " missing preview");

  const destinations = [...page.matchAll(/<a\b[^>]* href="([^"]+)"/g)].map((m) => new URL(m[1], url));
  const local = destinations.filter((link) => link.origin === origin).map((link) => link.pathname);
  assert.ok(!local.includes("/docs/introduction"), path + " links to the docs alias");
  links.set(path, local);

  const graph = [...html.matchAll(/<script\b[^>]*type="application\/ld\+json"[^>]*>([\s\S]*?)<\/script>/g)]
    .flatMap((m) => JSON.parse(m[1])["@graph"]);
  if (path === "/") {
    const app = graph.find((node) => node["@type"] === "SoftwareApplication");
    assert.equal(app?.["@id"], origin + "/#software");
    assert.equal(app?.identifier, "@mantitup/repro");
  }
  if (path === "/docs" || path.startsWith("/docs/") || path.startsWith("/guides/")) {
    const article = graph.find((node) => node["@type"] === "TechArticle");
    assert.equal(article?.about?.["@id"], origin + "/#software", path + " article identity");
    assert.ok(index.includes("(" + url.href + ")"), path + " missing from llms.txt");
    assert.ok(full.includes("Source: " + url.href + "\n"), path + " missing from llms-full.txt");
  }
}

const reachable = new Set(["/"]);
for (const path of reachable) {
  for (const link of links.get(path) ?? []) {
    if (paths.has(link)) reachable.add(link);
  }
}
for (const path of links.keys()) assert.ok(reachable.has(path), path + " has no link path from home");
console.log("Checked", links.size, "exported pages and", urls.length, "sitemap entries.");
