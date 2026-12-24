import type { SafetyPoint } from "@/types/safety";
import type { SectionCopy } from "@/types/copy";

export const safetyPoints: SafetyPoint[] = [
  {
    id: "copy",
    title: "Works on a copy",
    description:
      "Repro edits a temporary copy and saves the result in a separate folder. Your original files stay untouched.",
  },
  {
    id: "secrets",
    title: "Skips sensitive files",
    description:
      "Repro leaves out files like `.env` and `credentials.json`. Commands receive a limited set of environment variables.",
  },
  {
    id: "local",
    title: "Stays on your computer",
    description:
      "Reductions run locally. Review the code, package names and error messages before uploading a folder with `repro share`.",
  },
];

export const safetySection = {
  eyebrow: "Safety",
  title: "Careful with your code.",
  intro:
    "Tests and builds run with your permissions. Only run Repro on projects you trust.",
  more: "Read the safety guide",
} satisfies SectionCopy & { more: string };
