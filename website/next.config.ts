import { execFileSync } from "node:child_process";
import createMDX from "@next/mdx";
import type { NextConfig } from "next";

// Cloudflare builds from a clone without the full history, which the page dates need (src/lib/history.ts).
// It is fetched here because this file is read before the build starts its workers.
if (process.env.WORKERS_CI) {
  try {
    const git = (...args: string[]) => execFileSync("git", args, { encoding: "utf8", timeout: 60_000 });
    if (git("rev-parse", "--is-shallow-repository").trim() === "true") git("fetch", "--unshallow", "origin");
  } catch (error) {
    console.warn("The Git history could not be fetched, so pages are built without dates.", error);
  }
}

const nextConfig: NextConfig = {
  // The website has its own lockfile and dependencies, separate from the CLI tooling.
  turbopack: { root: __dirname },
  // Every page is built ahead of time into `out/`, which Cloudflare serves as
  // static assets (see wrangler.jsonc). Nothing runs on a server.
  output: "export",
  pageExtensions: ["ts", "tsx", "mdx"],
  reactStrictMode: true,
};

// Plugins are named as strings so that Turbopack can load them.
const withMDX = createMDX({
  options: {
    remarkPlugins: [["remark-gfm", {}]],
  },
});

export default withMDX(nextConfig);
