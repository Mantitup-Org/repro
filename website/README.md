# Repro website

The site for Repro: a home page, the docs, guides and install instructions. It uses Next.js (App Router), Tailwind CSS 4 and MDX.

## Run it

```sh
cd website
npm install
npm run dev        # http://localhost:3000
npm run build      # every page as static files in out/, and a type check
npm run check:search  # check the built HTML, sitemap, previews and agent files offline
npm run preview    # the built site in Cloudflare's runtime, at http://localhost:8787
npm run typecheck
```

## Deploy

The site is a static export: `npm run build` writes every page to `out/`, and a Cloudflare Worker serves those files at **https://repro.mantitup.tech**. Nothing runs on a server, so a page that needs one (cookies, request headers, dynamic routes without `generateStaticParams`) fails the build instead of failing in production.

[wrangler.jsonc](wrangler.jsonc) holds the Worker's settings: the custom domain, how paths map to `.html` files, and the 404 page. [public/_headers](public/_headers) sets the cache headers.

Cloudflare builds and deploys the site on every push to `main`, so merging a pull request puts it live. To deploy by hand instead:

```sh
npx wrangler login   # once
npm run deploy       # build, then upload out/
```

The domain `mantitup.tech` must be a zone in the same Cloudflare account. On the first deploy Cloudflare creates the DNS record and the certificate for `repro.mantitup.tech`. If a DNS record for `repro` already exists, delete it first.

The canonical links, the sitemap and `robots.txt` use `https://repro.mantitup.tech`. To build for another address, set `NEXT_PUBLIC_SITE_URL`.

## Add a page

Docs and guides are MDX files, listed in a config file that sets their order, title and description.

1. Add an entry to `src/config/docs.ts` (or `src/config/guides.ts`):

   ```ts
   { slug: "watch-mode", title: "Watch mode", description: "Reduce again when files change." }
   ```

2. Create `src/content/docs/watch-mode.mdx`. Start with the text; the title and description come from the config.

3. Add its search title and description to `src/config/search.ts`. Without them, search results and link previews show the title and description of the sidebar.

The sidebar, the previous and next links, the link preview (`/og/...png`), `llms.txt`, `llms-full.txt` and the sitemap update by themselves. The dates in the sitemap come from Git, so a build needs the full history. Cloudflare starts from a shallow clone, and `next.config.ts` fetches the rest there. A new section of the sidebar is a new group in the same file.

In MDX you can use Markdown, GitHub tables, fenced code blocks with a language and these components without importing them:

```mdx
<Callout type="tip" title="Optional title">Text</Callout>   {/* note, tip or warning */}
<Badge tone="neutral">Coming soon</Badge>                    {/* accent or neutral */}
<Command command="repro scan ." />
```

## Add a collection

A collection is a set of MDX pages under one URL, such as `/docs`. To add one, such as `/blog`:

1. a config file in `src/config` with its groups
2. an entry in `src/lib/collections.ts`
3. a folder in `src/content`
4. routes in `src/app/blog`, copied from `src/app/guides`

## Structure

```text
src/
  app/                 routes only: each page puts components together
  components/
    ui/                buttons, badges, cards, code blocks: no knowledge of Repro
    layout/            header, footer, logo
    content/           the docs and guides shell, sidebar, pager and page
    home/              one file per home page section
    install/           install methods
    mdx/               how MDX elements are drawn
  config/              site facts, navigation, and the order of docs and guides
  data/                what the pages show: examples, results, install methods, section text
  types/               the shape of everything in config and data, one file per subject
  content/             MDX pages, one folder per collection
  lib/                 fonts, class helper, collection helpers, formatting, motion easing
  styles/globals.css   design tokens and base styles
  mdx-components.tsx   required by @next/mdx
```

Components hold no hardcoded data. The text and numbers a page shows live in `src/data`, and their types and interfaces in `src/types`. `src/config` keeps what wires the site together: its name and URLs, the navigation and the docs and guides lists. Change a fact there, not in a component. In the copy, words in backticks are drawn as code and `[label](href)` as a link (see `components/ui/rich-text.tsx`), and words in braces such as `{lines}` are filled in by the component with `fill` from `lib/format.ts`.

## Design rules

The tokens in `src/styles/globals.css` enforce them, by removing the Tailwind defaults that would break them.

- Every section sits on one neutral light grey page (`canvas`), with no dividers between sections; panels are `panel` (white in the light theme). Anything on the page that must stand out, such as a selected tab, a panel or inline code, is `panel` with a `border` line. `surface` fills belong inside white panels. At the top of the page the header is transparent and as wide as the page; once you scroll it becomes a narrower floating, frosted bar with its links in the centre. Ink text and one yellow-orange accent (`accent`, `accent-soft`, `accent-ink`, `accent-line`).
- No gradients and no shadows. Borders separate panels; `surface` and `surface-strong` are the only fills.
- Buttons, badges and chips are pills (`rounded-full`). Panels use `rounded-lg` (8px) or `rounded-xl` (12px), small elements `rounded-md` (6px).
- Manrope for text (`font-sans`), Poppins for headings (`font-display`, applied to `h1` to `h4`). Code uses Berkeley Mono when it is installed, otherwise the system monospace font.
- Home page sections open with `SectionIntro`: a centred label, title and introduction.
- Type uses the named scale only: `text-hero`, `text-display`, `text-headline`, `text-body-lg`, `text-body`, `text-body-sm`, `text-label-lg`, `text-label`, `text-label-sm` and `text-code`, with `-mobile` sizes below the `sm` breakpoint.
- Small technical labels, such as section eyebrows, are uppercase monospace: use the `Eyebrow` component.
- Light, dark and system themes. Colours are tokens in `src/styles/globals.css`, and `:root.dark` gives each one its dark value, a soft charcoal rather than black. Use the tokens, never `white` or `black`: `bg-panel` for a white panel, `text-on-accent` (and `stroke-on-accent` in drawings) for anything on the yellow accent. The terminal stays dark in both themes. Use `dark:` only for the rare case a token cannot cover.
- The theme button in the header steps through System, Light and Dark; System is the default. A script in `<head>` (`src/lib/theme.ts`) applies the choice before the page paints and writes it on `<html>` as `data-theme-preference`, which picks the button's icon.
- Icons come from Solar, in the linear style: `import { BugIcon } from "@solar-icons/react/linear"`. Larger drawings live in `src/components/illustrations`.

## Motion

Animation uses Framer Motion, and stays off for people who ask their system for reduced motion (`MotionProvider` in the root layout).

- `Reveal` fades something up the first time it scrolls into view. `RevealGroup` and `RevealItem` do the same for a list, one item after another.
- The "How it works" section (`components/home/process.tsx`) pins itself while you scroll and plays its four steps, then lets the page go on. Its text and data are in `src/data/process.ts`.
- Lenis smooths wheel scrolling (`components/motion/smooth-scroll.tsx`). The page still scrolls natively, so sticky parts and scroll-linked animation work as usual; boxes that scroll on their own scroll natively, and readers who ask for reduced motion get plain scrolling. To scroll from code, use `scrollToTop` from that file rather than `window.scrollTo`.
- Sticky parts of the page sit below the header with `top-(--header-height)`; the variable is set in `globals.css`.
- On a page with a hero, the header hides its Get started button, because the hero has one, until the hero's own buttons (marked `data-hero-cta`) have scrolled up past the header; then the button fades in. The `hero-page:` variant matches pages that have a `data-hero` element. Other pages show the button from the start.
- The header slides away once you scroll down past the hero (the element marked `data-hero`, or 320px on pages without one) and comes back as soon as you scroll up. While it is hidden, `<html>` has `data-header-hidden`, and the `header-hidden:` variant lets other sticky parts, such as the docs sidebar, move up with it.
- Components that animate are client components; the content they wrap can still be rendered on the server.
