"use client";

import { useLayoutEffect } from "react";

import { paintPreference, readPreference, themeScript } from "@/lib/theme";

/**
 * Sets the theme before the first paint. The script runs from the server's
 * HTML; on the client its type turns to text/plain so React does not warn
 * about rendering a script, and suppressHydrationWarning covers the change.
 *
 * If React has to rebuild the page, for example because a browser extension
 * changed the HTML before React loaded, <html> loses the class the script
 * set. The layout effect puts it back before the browser paints.
 */
export function ThemeScript() {
  useLayoutEffect(() => {
    paintPreference(readPreference());
  }, []);

  return (
    <script
      type={typeof window === "undefined" ? "text/javascript" : "text/plain"}
      suppressHydrationWarning
      dangerouslySetInnerHTML={{ __html: themeScript }}
    />
  );
}
