import type { MetadataRoute } from "next";

import { site } from "@/config/site";

/** Written once at build time, as the static export requires. */
export const dynamic = "force-static";

export default function robots(): MetadataRoute.Robots {
  return {
    rules: { userAgent: "*", allow: "/" },
    sitemap: new URL("/sitemap.xml", site.url).toString(),
  };
}
