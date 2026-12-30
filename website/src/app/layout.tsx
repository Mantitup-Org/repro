import type { Metadata } from "next";
import type { ReactNode } from "react";

import { site } from "@/config/site";
import { skipLink } from "@/data/layout";
import { SiteSketches } from "@/components/illustrations/background";
import { PlanProvider } from "@/components/layout/plan";
import { SiteFooter } from "@/components/layout/site-footer";
import { SiteHeader } from "@/components/layout/site-header";
import { ThemeScript } from "@/components/layout/theme-script";
import { MotionProvider } from "@/components/motion/motion-provider";
import { SmoothScroll } from "@/components/motion/smooth-scroll";
import { PricingPreload } from "@/components/pricing/pricing-preload";
import { manrope, poppins } from "@/lib/fonts";
import "@/styles/globals.css";

// The public website serves this image for both apps on the shared domain.
const shareImage = {
  url: "/repro-share-light.png",
  width: 1200,
  height: 630,
  type: "image/png",
  alt: "repro. Turn a big bug into a tiny reproduction. Open source for JavaScript, TypeScript and Python.",
};

export const metadata: Metadata = {
  metadataBase: new URL(site.url),
  title: {
    default: `${site.name}: ${site.tagline}`,
    template: `%s · ${site.name}`,
  },
  description: site.description,
  authors: [{ name: "The Repro contributors", url: "/humans.txt" }],
  openGraph: { siteName: site.name, type: "website", images: [shareImage] },
  twitter: { card: "summary_large_image", images: [shareImage] },
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html
      lang="en"
      className={`${manrope.variable} ${poppins.variable}`}
      suppressHydrationWarning
    >
      <head>
        <ThemeScript />
        {/* Errors on this site, for ourselves. "own" is no key: it only works on this site. */}
        <script async src="/catch.js" data-key="own" />
      </head>
      {/* Extensions can add body attributes such as cz-shortcut-listen before hydration. */}
      <body className="flex min-h-screen flex-col" suppressHydrationWarning>
        <a
          href="#main"
          className="sr-only z-50 rounded-full bg-accent px-4 py-2 text-label text-on-accent focus:not-sr-only focus:fixed focus:left-4 focus:top-4"
        >
          {skipLink}
        </a>
        <PricingPreload />
        <SmoothScroll />
        <PlanProvider>
          <MotionProvider>
            <SiteHeader />
            <main id="main" className="relative isolate flex-1">
              <SiteSketches />
              {children}
            </main>
            <SiteFooter />
          </MotionProvider>
        </PlanProvider>
      </body>
    </html>
  );
}
