import type { ThemePreference } from "@/types/theme";

/** Where the reader's choice is kept between visits. */
export const themeStorageKey = "repro-theme";

/** The order the theme button steps through. "system" comes first, as the default. */
export const themePreferences: ThemePreference[] = ["system", "light", "dark"];

export function nextPreference(preference: ThemePreference): ThemePreference {
  return themePreferences[(themePreferences.indexOf(preference) + 1) % themePreferences.length];
}

/** Sent on window whenever the choice changes on this page. */
const changeEvent = "repro-theme-change";

const darkQuery = "(prefers-color-scheme: dark)";

/**
 * Runs in <head> before the page is painted, so a dark page never flashes
 * white. It must stay plain JavaScript with no imports.
 */
export const themeScript = `(function(){try{var t=localStorage.getItem("${themeStorageKey}");var d=t==="dark"||(t!=="light"&&matchMedia("${darkQuery}").matches);var r=document.documentElement;r.classList.toggle("dark",d);r.dataset.themePreference=t==="light"||t==="dark"?t:"system"}catch(e){}})()`;

export function readPreference(): ThemePreference {
  try {
    const stored = localStorage.getItem(themeStorageKey);
    return stored === "light" || stored === "dark" ? stored : "system";
  } catch {
    return "system";
  }
}

/**
 * Put the page in the colours a choice stands for, without storing it. The
 * choice is also written on <html>, so the button shows its icon before
 * React has loaded.
 */
export function paintPreference(preference: ThemePreference) {
  const root = document.documentElement;
  const dark = preference === "dark" || (preference === "system" && matchMedia(darkQuery).matches);
  root.classList.toggle("dark", dark);
  root.dataset.themePreference = preference;
}

/** Apply a choice to the page and remember it. */
export function applyPreference(preference: ThemePreference) {
  paintPreference(preference);
  try {
    if (preference === "system") localStorage.removeItem(themeStorageKey);
    else localStorage.setItem(themeStorageKey, preference);
  } catch {
    // Private windows may refuse storage; the choice then lasts for this page only.
  }
  window.dispatchEvent(new Event(changeEvent));
}

/**
 * Calls `onChange` when the choice changes here or in another tab, and keeps
 * the page in step with the operating system while the choice is "system".
 */
export function subscribeToPreference(onChange: () => void) {
  const media = matchMedia(darkQuery);
  const onSystemChange = () => {
    if (readPreference() === "system") paintPreference("system");
  };
  const onStorage = (event: StorageEvent) => {
    if (event.key !== themeStorageKey && event.key !== null) return;
    paintPreference(readPreference());
    onChange();
  };

  media.addEventListener("change", onSystemChange);
  window.addEventListener("storage", onStorage);
  window.addEventListener(changeEvent, onChange);
  return () => {
    media.removeEventListener("change", onSystemChange);
    window.removeEventListener("storage", onStorage);
    window.removeEventListener(changeEvent, onChange);
  };
}
