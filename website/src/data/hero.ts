import { site } from "@/config/site";
import type { LinkCopy } from "@/types/copy";

/** The top of the home page. */
export const hero = {
  eyebrow: "Open source",
  languages: [
    { name: "JavaScript", icon: "javascript", soon: false },
    { name: "TypeScript", icon: "typescript", soon: false },
    { name: "Python", icon: "python", soon: false },
    { name: "Go", icon: "go", soon: true },
    { name: "C++", icon: "cplusplus", soon: true },
    { name: "Java", icon: "java", soon: true },
  ],
  title: site.tagline,
  intro: site.description,
  command: "repro scan ./my-app",
  primary: { label: "Get started", href: "/docs/quick-start" } satisfies LinkCopy,
  secondary: { label: "Read the docs", href: "/docs" } satisfies LinkCopy,
};
