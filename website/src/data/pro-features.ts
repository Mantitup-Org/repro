export const proSection = {
  eyebrow: "Repro Pro",
  title: "Share the bug. Check the fix.",
  intro: "Share a JavaScript, TypeScript or Python reproduction privately, review it with your team and draft a regression test.",
  previewIntro: "Follow a one-cent discount error from the first report to the fix.",
  tabsLabel: "Repro Pro preview",
  pause: "Pause autoplay",
  play: "Start autoplay",
  preview: "Preview",
  pricing: "Compare Free and Pro",
};

// Illustrative previews, based on examples/pricing.
export const proFeatures = [
  {
    id: "share",
    title: "Private sharing",
    headline: "Send just the reduced project.",
    description: "Review the files before you share them with your team. Limit the link to specific GitHub users, set an expiry date or revoke access early.",
    caption: "pricing-repro",
  },
  {
    id: "review",
    title: "Team review",
    headline: "Discuss the failing line.",
    description: "Review the reduced source and recorded error together. Leave a comment or download the folder to replay the bug locally.",
    caption: "Team discussion",
  },
  {
    id: "test",
    title: "Regression tests",
    headline: "Keep the bug from coming back.",
    description: "Generate a test for your project’s runner, including pytest and unittest for Python. Review the expected result before adding it to your suite.",
    caption: "discounts.test.ts",
  },
  {
    id: "ci",
    title: "Bug history",
    headline: "Keep a record of the fix.",
    description: "Add the reproduction to your team’s history. Mark the discount bug fixed when the test passes. The title and status stay visible after the files expire.",
    caption: "Team history",
  },
] as const;

export type ProFeature = (typeof proFeatures)[number];
