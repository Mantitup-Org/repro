import type { LinkCopy, PageCopy } from "@/types/copy";

/** The pages that are not MDX. Docs and guides are in `src/content`. */
export const installPage = {
  eyebrow: "Install",
  title: "Get Repro on your machine",
  intro:
    "Install Repro from npm, or run it once with npx. It reads your project with the tools the project already has installed.",
  meta: {
    title: "Install",
    description: "Install Repro from npm, or run it once with npx, on Windows, macOS and Linux.",
  },
  check: {
    title: "Check that it works",
    body: "Run `repro --help`. Then follow the [quick start](/docs/quick-start) to reduce your first failure.",
  },
  requirements: "Requirements",
  details: {
    title: "Installation details",
    description: "Updating, uninstalling and supported platforms.",
    href: "/docs/installation",
  },
} satisfies PageCopy & Record<string, unknown>;

export const guidesPage = {
  eyebrow: "Guides",
  title: "Learn by reducing a real bug.",
  intro:
    "Follow a bug from the first error to a small project you can share. Start with the shop example or pick a bug like yours.",
  meta: {
    title: "Guides",
    description: "Step-by-step walkthroughs for the bugs people meet most often.",
  },
} satisfies PageCopy;

export const notFoundPage = {
  eyebrow: "Error 404",
  title: "This page could not be found",
  intro: "It may have moved. The docs and guides are a good place to look.",
  links: [
    { label: "Home", href: "/" },
    { label: "Docs", href: "/docs" },
  ] satisfies LinkCopy[],
};
