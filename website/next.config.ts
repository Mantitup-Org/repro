import createMDX from "@next/mdx";
import type { NextConfig } from "next";

const nextConfig: NextConfig = {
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
