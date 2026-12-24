export const proSection = {
  eyebrow: "Repro Pro",
  title: "Share the bug. Check the fix.",
  intro: "Repro Pro adds private sharing, team review and regression tests to the free CLI.",
  previewIntro: "Follow a one-cent discount error from the first report to the fix.",
  tabsLabel: "Repro Pro preview",
  pause: "Pause autoplay",
  play: "Start autoplay",
  preview: "Preview",
  pricing: "Compare Free and Pro",
};

// Illustrative previews, based on examples/pricing. Managed CI is not built yet.
export const proFeatures = [
  {
    id: "share",
    title: "Private sharing",
    headline: "Send just the reduced project.",
    description: "Review the files before you upload them to Repro Cloud. Limit the link to specific GitHub users, set an expiry date or revoke access early.",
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
    description: "Generate a draft test from the reproduction. Review the expected result, then add the test to your suite alongside the fix.",
    caption: "discounts.test.ts",
  },
  {
    id: "ci",
    title: "Managed CI",
    headline: "Check the fix across systems.",
    description: "Planned for Pro: run the same check across operating systems and Node.js versions. Compare the results to see whether a fix holds outside your development machine.",
    caption: "Environment matrix",
  },
] as const;

export type ProFeature = (typeof proFeatures)[number];
