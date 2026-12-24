import { ArrowRightUpIcon, HamburgerMenuIcon } from "@solar-icons/react/linear";

import { headerLinks } from "@/config/navigation";
import { header } from "@/data/layout";
import { ButtonLink } from "@/components/ui/button";
import { HeaderFrame } from "./header-frame";
import { HideOnPage } from "./hide-on-page";
import { Logo } from "./logo";
import { NavLink } from "./nav-link";
import { ThemeToggle } from "./theme-toggle";

const linkClasses =
  "inline-flex h-9 items-center rounded-full px-3.5 text-label-lg text-muted transition-colors hover:text-ink";

/**
 * Floating: a narrow frosted pill. At the top of the page (`data-top` on the
 * header): transparent, with no line or blur, as wide as the page.
 */
const barClasses = [
  "relative mx-auto flex h-14 w-full items-center gap-6 rounded-full border pl-5 pr-2.5 sm:pl-8 sm:pr-3 md:grid md:h-16 md:grid-cols-[1fr_auto_1fr] md:px-3",
  "max-w-[56rem] border-panel/80 bg-panel/75 backdrop-blur-xl backdrop-saturate-150 dark:border-border-strong/70 dark:bg-panel/90",
  "group-data-top:max-w-page group-data-top:border-transparent group-data-top:bg-transparent group-data-top:backdrop-blur-none",
  "transition-[max-width,background-color,border-color,backdrop-filter] duration-300 ease-out motion-reduce:transition-none",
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

export function SiteHeader() {
  return (
    <HeaderFrame>
      <div className={barClasses}>
        {/* The bar's padding is equal on both sides from md up, so the links sit in the true centre. */}
        <div className="flex justify-self-start md:pl-5">
          <Logo />
        </div>
        <nav aria-label={header.mainNavLabel} className="hidden items-center md:flex">
          {headerLinks.map((link) => (
            <NavLink key={link.href} href={link.href} outside={link.outside} className={linkClasses} activeClassName="text-ink dark:text-accent-ink">
              {link.title}
            </NavLink>
          ))}
        </nav>
        <div className="hidden items-center justify-self-end md:flex">
          <ThemeToggle />
          <ButtonLink
            className="ml-2"
            href={header.github.href}
            external
            variant="ghost"
            trailingIcon={<ArrowRightUpIcon size={16} aria-hidden />}
          >
            {header.github.label}
          </ButtonLink>
          <HideOnPage href={header.start.href}>
            <div className={startSlotClasses}>
              <ButtonLink href={header.start.href} className="ml-2">
                {header.start.label}
              </ButtonLink>
            </div>
          </HideOnPage>
        </div>
        <div className="ml-auto flex items-center gap-1 md:hidden">
          <ThemeToggle />
          <MobileMenu />
        </div>
      </div>
    </HeaderFrame>
  );
}

/** A menu that opens without JavaScript. */
function MobileMenu() {
  return (
    <details>
      <summary
        aria-label={header.menuLabel}
        className="flex size-9 cursor-pointer list-none items-center justify-center rounded-full bg-panel text-ink-soft [&::-webkit-details-marker]:hidden"
      >
        <HamburgerMenuIcon size={18} aria-hidden />
      </summary>
      <nav
        aria-label={header.mobileNavLabel}
        className="absolute inset-x-0 top-[calc(100%+0.5rem)] rounded-xl border border-border bg-panel px-5 pb-5 pt-2"
      >
        <ul className="flex flex-col">
          {headerLinks.map((link) => (
            <li key={link.href}>
              <NavLink
                href={link.href}
                outside={link.outside}
                className="block py-3 text-label-lg text-ink-soft"
                activeClassName="text-ink dark:text-accent-ink"
              >
                {link.title}
              </NavLink>
            </li>
          ))}
          <li>
            <a
              href={header.github.href}
              target="_blank"
              rel="noreferrer"
              className="block py-3 text-label-lg text-ink-soft"
            >
              {header.github.label}
            </a>
          </li>
        </ul>
        <HideOnPage href={header.start.href}>
          <ButtonLink href={header.start.href} className="mt-3 w-full">
            {header.start.label}
          </ButtonLink>
        </HideOnPage>
      </nav>
    </details>
  );
}
