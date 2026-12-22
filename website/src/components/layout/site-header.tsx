import { ArrowRightUpIcon, HamburgerMenuIcon } from "@solar-icons/react/linear";

import { headerLinks } from "@/config/navigation";
import { header } from "@/data/layout";
import { ButtonLink } from "@/components/ui/button";
import { HeaderFrame } from "./header-frame";
import { Logo } from "./logo";
import { NavLink } from "./nav-link";
import { ThemeToggle } from "./theme-toggle";

const linkClasses =
  "inline-flex h-8 items-center rounded-full px-3 text-label text-muted transition-colors hover:text-ink";

export function SiteHeader() {
  return (
    <HeaderFrame>
      <div className="relative mx-auto flex h-14 w-full max-w-page items-center gap-6 rounded-full border border-panel/80 bg-panel/75 dark:border-border/80 pl-5 backdrop-blur-xl backdrop-saturate-150 pr-2.5 sm:pl-8 sm:pr-3">
        <Logo />
        <nav aria-label={header.mainNavLabel} className="hidden items-center md:flex">
          {headerLinks.map((link) => (
            <NavLink key={link.href} href={link.href} className={linkClasses} activeClassName="text-ink">
              {link.title}
            </NavLink>
          ))}
        </nav>
        <div className="ml-auto hidden items-center gap-2 md:flex">
          <ThemeToggle />
          <ButtonLink
            href={header.github.href}
            external
            variant="ghost"
            size="sm"
            trailingIcon={<ArrowRightUpIcon size={14} aria-hidden />}
          >
            {header.github.label}
          </ButtonLink>
          <ButtonLink href={header.start.href} size="sm">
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
