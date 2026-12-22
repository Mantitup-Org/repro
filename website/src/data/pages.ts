import type { LinkCopy, PageCopy } from "@/types/copy";

/** The pages that are not MDX. Docs and guides are in `src/content`. */
export const installPage = {
  eyebrow: "Install",
  title: "Get Repro on your machine",
  intro:
    "Repro is a single program written in Rust, with no third-party crates. It reads your project with the tools the project already has installed.",
  meta: {
    title: "Install",
    description: "Install Repro with Cargo or build it from source. An npm package is planned.",
  },
  npm: {
    title: "Coming soon to npm",
    body: "We are publishing Repro to npm soon. Then you can install it with npm and run it without installing Rust on your computer. Until then, install it with Cargo as shown below.",
  },
  available: "Available",
  planned: "Coming soon",
  check: {
    title: "Check that it works",
    body: "Run `repro --help`. Then follow the [quick start](/docs/quick-start) to reduce your first failure.",
  },
  requirements: "Requirements",
  details: {
    title: "Installation details",
    description: "Updating, uninstalling, and running Repro on Linux and macOS.",
    href: "/docs/installation",
  },
} satisfies PageCopy & Record<string, unknown>;

export const guidesPage = {
  eyebrow: "Guides",
  title: "Learn by reducing a real bug",
  intro:
    "Each guide starts from one of the example projects in the repository, so your numbers should match ours.",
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
