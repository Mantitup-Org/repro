import { ArrowRightUpIcon, HamburgerMenuIcon } from "@solar-icons/react/linear";

import { headerLinks } from "@/config/navigation";
import { header } from "@/data/layout";
import { ButtonLink } from "@/components/ui/button";
import { HeaderFrame } from "./header-frame";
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
  "max-w-[56rem] border-panel/80 bg-panel/75 backdrop-blur-xl backdrop-saturate-150 dark:border-border/80",
  "group-data-top:max-w-page group-data-top:border-transparent group-data-top:bg-transparent group-data-top:backdrop-blur-none",
  "transition-[max-width,background-color,border-color,backdrop-filter] duration-300 ease-out motion-reduce:transition-none",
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
            <NavLink key={link.href} href={link.href} className={linkClasses} activeClassName="text-ink">
              {link.title}
            </NavLink>
          ))}
        </nav>
        <div className="hidden items-center gap-2 justify-self-end md:flex">
          <ThemeToggle />
          <ButtonLink
            href={header.github.href}
            external
            variant="ghost"
            trailingIcon={<ArrowRightUpIcon size={16} aria-hidden />}
          >
            {header.github.label}
          </ButtonLink>
          <ButtonLink href={header.start.href}>
            {header.start.label}
          </ButtonLink>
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
                className="block py-3 text-label-lg text-ink-soft"
                activeClassName="text-ink"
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
        <ButtonLink href={header.start.href} className="mt-3 w-full">
          {header.start.label}
        </ButtonLink>
      </nav>
    </details>
  );
}
