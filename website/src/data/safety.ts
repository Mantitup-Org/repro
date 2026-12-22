import type { SafetyPoint } from "@/types/safety";
import type { SectionCopy } from "@/types/copy";

/** The "Safety" section on the home page. */
export const safetyPoints: SafetyPoint[] = [
  {
    id: "copy",
    title: "Works on a copy",
    description:
      "Your project is never modified. Installed packages are linked in one by one, so caches and build output stay out.",
  },
  {
    id: "secrets",
    title: "Leaves secrets behind",
    description:
      "Files such as .env and credentials.json are never copied, and commands get a short list of environment variables.",
  },
  {
    id: "local",
    title: "Stays on your computer",
    description:
      "Nothing is uploaded. Review the remaining code, package names and messages before you share a reproduction.",
  },
];

export const safetySection = {
  eyebrow: "Safety",
  title: "Careful with your code.",
  intro:
    "Running tests and builds means running your project's code, many times. Repro keeps that contained.",
} satisfies SectionCopy;
