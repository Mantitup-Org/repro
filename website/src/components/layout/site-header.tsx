import { ArrowRightUpIcon, CloseIcon, HamburgerMenuIcon } from "@solar-icons/react/linear";

import { headerLinks } from "@/config/navigation";
import { header } from "@/data/layout";
import { ButtonLink } from "@/components/ui/button";
import { SessionAction } from "./session-action";
import { GitHubIcon } from "@/components/ui/github-icon";
import { HideOnPage } from "./hide-on-page";
import { HeaderFrame } from "./header-frame";
import { Logo } from "./logo";
import { NavLink } from "./nav-link";
import { ThemeToggle } from "./theme-toggle";

// Leave the hero open at the top, then float above the content on scroll.
const barClasses = [
  "relative mx-auto flex h-14 w-full max-w-[61rem] items-center rounded-full border pl-4 pr-1.5 sm:pl-6 md:grid md:h-16 md:grid-cols-[1fr_auto_1fr] md:gap-2 md:px-3",
  "border-border bg-panel/90 backdrop-blur-xl",
  "group-data-top:max-w-page group-data-top:border-transparent group-data-top:bg-transparent group-data-top:backdrop-blur-none",
  "motion-safe:transition-[max-width,background-color,border-color,backdrop-filter] motion-safe:duration-300 motion-safe:ease-out",
].join(" ");

/**
 * The Get started button. On a page with a hero, which has its own button,
 * it waits until the hero's buttons have scrolled up past the header, then
 * widens its slot and fades in. `invisible` keeps it out of the tab order while hidden.
 * The page it leads to does not show it at all.
 */
const startSlotClasses = [
  // The padding leaves room for the focus ring; the negative margins cancel it out.
  "-my-1 -mr-1 overflow-hidden py-1 pr-1 transition-[max-width,opacity,translate,visibility,margin,padding] duration-300 ease-out motion-reduce:transition-none",
  "max-w-40 opacity-100",
  "hero-page:invisible hero-page:mr-0 hero-page:max-w-0 hero-page:translate-x-2 hero-page:pr-0 hero-page:opacity-0",
  "group-data-past-hero:visible group-data-past-hero:-mr-1 group-data-past-hero:max-w-40 group-data-past-hero:translate-x-0 group-data-past-hero:pr-1 group-data-past-hero:opacity-100",
].join(" ");

/** A smaller version of the brush stroke under the hero headline. */
function LinkLabel({ title }: { title: string }) {
  return (
    <span className="relative">
      {title}
      <svg
        aria-hidden
        viewBox="0 0 60 7"
        preserveAspectRatio="none"
        className="absolute -inset-x-0.5 -bottom-1.5 h-1.5 w-[calc(100%+4px)] origin-left scale-x-0 fill-accent group-aria-[current=page]/link:scale-x-100 group-hover/link:scale-x-100 group-focus-visible/link:scale-x-100 motion-safe:transition-transform motion-safe:duration-200 motion-safe:ease-out"
      >
        <path d="M1 5Q26-1 56 1.5Q61 2 59 3.5Q58 4 53 3.8Q30 2.6 2 6.5Q-1 6.6 1 5Z" />
      </svg>
    </span>
  );
}

export function SiteHeader() {
  return (
    <HeaderFrame>
      <div className={barClasses}>
        <div className="justify-self-start md:pl-1 min-[850px]:pl-3">
          <Logo />
        </div>
        <nav aria-label={header.mainNavLabel} className="hidden items-center md:flex lg:gap-1">
          {headerLinks.map((link) => (
            <NavLink
              key={link.href}
              href={link.href}
              className="group/link inline-flex h-11 items-center whitespace-nowrap rounded-lg px-2 text-label min-[850px]:px-2.5 min-[850px]:text-label-lg text-ink-soft transition-colors hover:text-ink aria-[current=page]:text-ink lg:px-3.5"
            >
              <LinkLabel title={link.title} />
            </NavLink>
          ))}
        </nav>
        <div className="ml-auto flex items-center">
          <ThemeToggle />
          <div className="hidden items-center md:flex">
            <span aria-hidden className="mx-1.5 h-5 w-px bg-border-strong" />
            <a
              href={header.github.href}
              target="_blank"
              rel="noreferrer"
              className="group/github inline-flex h-10 items-center gap-2 rounded-full px-2.5 text-label-lg text-ink-soft transition-colors hover:text-ink"
            >
              <GitHubIcon size={19} />
              <span className="sr-only lg:not-sr-only">{header.github.label}</span>
              <ArrowRightUpIcon
                size={15}
                aria-hidden
                className="-ml-1 hidden text-muted lg:block motion-safe:transition-transform motion-safe:group-hover/github:translate-x-0.5 motion-safe:group-hover/github:-translate-y-0.5"
              />
            </a>
            <SessionAction>
              <HideOnPage href={header.start.href}>
                <div className={startSlotClasses}>
                  <ButtonLink href={header.start.href} className="ml-2 max-lg:px-3 max-lg:text-label lg:ml-3">
                    {header.start.label}
                  </ButtonLink>
                </div>
              </HideOnPage>
            </SessionAction>
          </div>
          <MobileMenu />
        </div>
      </div>
    </HeaderFrame>
  );
}

const rowClasses =
  "group/link flex min-h-12 items-center gap-3 rounded-lg px-3 text-label-lg text-ink-soft transition-colors hover:bg-surface aria-[current=page]:text-ink";

/** Native disclosure keeps the links available before hydration. */
function MobileMenu() {
  return (
    <details className="group/menu md:hidden">
      <summary
        aria-label={header.menuLabel}
        className="flex size-11 cursor-pointer list-none items-center justify-center rounded-full text-ink-soft transition-colors hover:bg-surface group-open/menu:bg-surface [&::-webkit-details-marker]:hidden"
      >
        <HamburgerMenuIcon size={22} aria-hidden className="group-open/menu:hidden" />
        <CloseIcon size={22} aria-hidden className="hidden group-open/menu:block" />
      </summary>
      <nav
        aria-label={header.mobileNavLabel}
        data-lenis-prevent
        className="absolute inset-x-0 top-[calc(100%+0.5rem)] max-h-[calc(100dvh-6rem)] overflow-y-auto overscroll-contain rounded-xl border border-border bg-panel p-3"
      >
        {headerLinks.map(({ href, title, icon: Icon }) => (
          <NavLink key={href} href={href} className={rowClasses}>
            <Icon size={20} aria-hidden className="text-muted group-aria-[current=page]/link:text-accent-ink" />
            <LinkLabel title={title} />
          </NavLink>
        ))}
        <div className="mx-3 my-1 border-t border-border" />
        <a href={header.github.href} target="_blank" rel="noreferrer" className={rowClasses}>
          <GitHubIcon size={20} className="text-muted" />
          {header.github.label}
          <ArrowRightUpIcon size={18} aria-hidden className="ml-auto text-muted" />
        </a>
        <SessionAction mobile>
          <HideOnPage href={header.start.href}>
            <ButtonLink href={header.start.href} className="mt-2 h-11 w-full">
              {header.start.label}
            </ButtonLink>
          </HideOnPage>
        </SessionAction>
      </nav>
    </details>
  );
}
