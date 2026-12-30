import { site } from "@/config/site";
import type { AiLogoName } from "@/components/ui/ai-logo";
import type { LinkCopy } from "@/types/copy";

/** Text in the header, on every page. Its links are in `@/config/navigation`. */
export const header = {
  logoLabel: `${site.name} home`,
  wordmark: "repro",
  mainNavLabel: "Main",
  mobileNavLabel: "Mobile",
  menuLabel: "Menu",
  github: { label: "GitHub", href: site.repository } satisfies LinkCopy,
  start: { label: "Get started", href: "/docs/quick-start" } satisfies LinkCopy,
};

/** Text in the footer, on every page. Its link groups are in `@/config/navigation`. */
export const footer = {
  title: site.tagline,
  note: "Reproductions stay on your computer until you choose to share them.",
  start: { label: "Get started", href: "/docs/quick-start" } satisfies LinkCopy,
  github: { label: "View on GitHub", href: site.repository } satisfies LinkCopy,
  wordmark: "repro",
  copyright: "© {year} {name} contributors · {license}",
  backToTop: "Back to top",
};

/**
 * The row of AI assistants in the footer. `chat` is the address of a new chat,
 * up to the question. Checked in December 2026: Qwen reads `text`. Gemini, and
 * Grok for someone who is not signed in, open with an empty box, which is why
 * the question is copied too.
 */
export const askAi = {
  title: "Ask AI about us",
  note: "Opens a chat about Repro. The question is copied too, so you can paste it if the box is empty.",
  label: "Ask {name} about Repro",
  question: `Read ${site.url}/llms.txt and tell me what Repro is, how it turns a big bug into a small reproduction, and when I should use it.`,
  assistants: [
    { name: "ChatGPT", logo: "openai", chat: "https://chatgpt.com/?q=" },
    { name: "Claude", logo: "claude", chat: "https://claude.ai/new?q=" },
    { name: "Gemini", logo: "gemini", chat: "https://gemini.google.com/app?q=" },
    { name: "Grok", logo: "grok", chat: "https://grok.com/?q=" },
    { name: "Perplexity", logo: "perplexity", chat: "https://www.perplexity.ai/search?q=" },
    { name: "Qwen", logo: "qwen", chat: "https://chat.qwen.ai/?text=" },
  ] satisfies { name: string; logo: AiLogoName; chat: string }[],
};

/** The first link on every page, for keyboard users. */
export const skipLink = "Skip to content";
