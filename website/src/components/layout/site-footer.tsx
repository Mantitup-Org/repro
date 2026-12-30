import { GitHubIcon } from "@/components/ui/github-icon";
import Link from "next/link";

import { footerGroups } from "@/config/navigation";
import { site } from "@/config/site";
import { footer } from "@/data/layout";
import { fill } from "@/lib/format";
import { FooterSketches } from "@/components/illustrations/background";
import { ButtonLink } from "@/components/ui/button";
import { Container } from "@/components/ui/container";
import { AskAi } from "./ask-ai";
import { ProTag } from "./plan";
import { PolicyLinks } from "./policy-links";
import { BackToTop } from "./back-to-top";

const linkClasses = "text-body text-muted transition-colors hover:text-ink";

export function SiteFooter() {
  return (
    <footer className="mt-8 overflow-hidden dark:bg-linear-to-b dark:from-transparent dark:to-terminal">
      <Container>
        <div className="grid gap-14 border-t border-border pt-16 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] lg:gap-10">
          <div className="max-w-md">
            <p className="font-display text-[28px] font-semibold leading-[1.15] text-ink">
              {footer.title}
            </p>
            <p className="mt-4 text-body text-muted">{footer.note}</p>
            <div className="mt-6 flex flex-wrap gap-2 sm:gap-3">
              <ButtonLink href={footer.start.href} className="max-sm:px-3 max-sm:text-label">
                {footer.start.label}
              </ButtonLink>
              <ButtonLink
                href={footer.github.href}
                external
                variant="secondary"
                icon={<GitHubIcon size={17} />}
                className="max-sm:px-3 max-sm:text-label"
              >
                {footer.github.label}
              </ButtonLink>
            </div>
            <AskAi />
          </div>

          <div className="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-4">
            {footerGroups.map((group) => (
              <div key={group.title}>
                <h2 className="font-mono text-code font-normal uppercase text-subtle">{group.title}</h2>
                <ul className="mt-5 space-y-3">
                  {group.links.map((link) => (
                    <li key={link.href}>
                      {link.external ? (
                        <a href={link.href} target="_blank" rel="noreferrer" className={linkClasses}>
                          {link.title}
                        </a>
                      ) : (
                        <Link href={link.href} className={linkClasses}>
                          {link.title}
                        </Link>
                      )}
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        </div>

        {/* About 2.5em wide, so the size below fills the container. Its glyphs reach above
            the line box, so it must not take the pointer from the links above it. */}
        <p
          aria-hidden
          className="pointer-events-none relative mt-8 select-none whitespace-nowrap pb-[0.3em] text-center font-sans text-[min(432px,calc((100vw-2.5rem)*0.395))] font-[700] leading-[0.8] tracking-[-0.06em] text-ink sm:text-[min(432px,calc((100vw-4rem)*0.395))] lg:mt-10"
        >
          <span className="relative inline-block">
            {footer.wordmark}<span className="text-accent">.</span>
            <ProTag large />
          </span>
          <FooterSketches />
        </p>

        <div className="flex flex-col gap-4 border-t border-border py-6 text-body-sm text-muted sm:flex-row sm:flex-wrap sm:items-center sm:justify-between">
          <p>
            {fill(footer.copyright, {
              year: new Date().getFullYear(),
              name: site.name,
              license: site.license,
            })}
          </p>
          <PolicyLinks />
          <BackToTop className="-ml-3 self-start sm:ml-0 sm:self-auto" />
        </div>
      </Container>
    </footer>
  );
}
