import type { Metadata } from "next";
import type { ReactNode } from "react";

import { site } from "@/config/site";
import { skipLink } from "@/data/layout";
import { SiteSketches } from "@/components/illustrations/background";
import { SiteFooter } from "@/components/layout/site-footer";
import { SiteHeader } from "@/components/layout/site-header";
import { ThemeScript } from "@/components/layout/theme-script";
import { MotionProvider } from "@/components/motion/motion-provider";
import { SmoothScroll } from "@/components/motion/smooth-scroll";
import { manrope, poppins } from "@/lib/fonts";
import "@/styles/globals.css";

export const metadata: Metadata = {
  metadataBase: new URL(site.url),
  title: {
    default: `${site.name} : ${site.tagline}`,
    template: `%s · ${site.name}`,
  },
  description: site.description,
  openGraph: { siteName: site.name, type: "website" },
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
      </head>
      <body className="flex min-h-screen flex-col">
        <a
          href="#main"
          className="sr-only z-50 rounded-full bg-accent px-4 py-2 text-label text-on-accent focus:not-sr-only focus:fixed focus:left-4 focus:top-4"
        >
          {skipLink}
        </a>
        <SmoothScroll />
        <MotionProvider>
          <SiteHeader />
          <main id="main" className="relative isolate flex-1">
            <SiteSketches />
            {children}
          </main>
          <SiteFooter />
        </MotionProvider>
      </body>
    </html>
  );
}
