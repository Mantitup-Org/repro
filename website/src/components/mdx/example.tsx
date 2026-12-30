"use client";

import Image from "next/image";
import { usePathname } from "next/navigation";
import { createContext, useContext, useEffect, useState, type ReactNode } from "react";

import { CodeBlock } from "@/components/ui/code-block";
import { cn } from "@/lib/cn";

type Language = "js" | "python";
const preference = "repro.docs.language";
const LanguageContext = createContext<{ language: Language; choose: (value: Language) => void }>({
  language: "js",
  choose: () => {},
});

export function ExampleLanguageProvider({ children }: { children: ReactNode }) {
  const [language, setLanguage] = useState<Language>("js");
  const pathname = usePathname();

  useEffect(() => {
    const requested = new URLSearchParams(window.location.search).get("lang");
    try {
      if (requested === "python" || requested === "js") {
        setLanguage(requested);
        localStorage.setItem(preference, requested);
      } else {
        setLanguage(localStorage.getItem(preference) === "python" ? "python" : "js");
      }
    } catch {
      // The layout still shares the selection when storage is disabled.
    }
  }, [pathname]);

  function choose(value: Language) {
    setLanguage(value);
    const url = new URL(window.location.href);
    url.searchParams.set("lang", value);
    window.history.replaceState(null, "", url);
    try {
      localStorage.setItem(preference, value);
    } catch {
      // Keep the current session usable in private browsing.
    }
  }

  return <LanguageContext.Provider value={{ language, choose }}>{children}</LanguageContext.Provider>;
}

export function ForLanguage({ lang, children }: { lang: Language; children: ReactNode }) {
  // Both languages are in the page, so search engines can read the one that is not chosen.
  return <div className={useContext(LanguageContext).language === lang ? "contents" : "hidden"}>{children}</div>;
}

const choices = [
  { id: "js", label: "JS/TS", icons: ["javascript", "typescript"] },
  { id: "python", label: "Python", icons: ["python"] },
] as const;

export function Example({ js, python, source = false }: { js: string; python: string; source?: boolean }) {
  const { language, choose } = useContext(LanguageContext);
  const switcher = (
    <div role="group" aria-label="Example language" className="flex items-center gap-1">
      {choices.map(({ id, label, icons }) => (
        <button
          type="button"
          key={id}
          aria-pressed={language === id}
          onClick={() => choose(id)}
          className={cn(
            "inline-flex h-8 items-center gap-1.5 rounded-md px-2 text-label-sm transition-colors",
            language === id
              ? "bg-accent-soft text-accent-ink ring-1 ring-inset ring-accent-line"
              : "text-muted hover:bg-surface-strong hover:text-ink",
          )}
        >
          <span className="flex gap-0.5">
            {icons.map((icon) => (
              <Image key={icon} src={`/languages/${icon}.svg`} width={15} height={15} alt="" unoptimized />
            ))}
          </span>
          {label}
        </button>
      ))}
    </div>
  );
  return (
    <CodeBlock
      code={language === "python" ? python : js}
      language={source ? language : "sh"}
      switcher={switcher}
    />
  );
}
