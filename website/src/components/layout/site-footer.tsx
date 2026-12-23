import { ArrowRightUpIcon } from "@solar-icons/react/linear";
import Link from "next/link";

import { footerGroups } from "@/config/navigation";
import { site } from "@/config/site";
import { footer } from "@/data/layout";
import { fill } from "@/lib/format";
import { FooterSketches } from "@/components/illustrations/background";
import { ButtonLink } from "@/components/ui/button";
import { Container } from "@/components/ui/container";
import { BackToTop } from "./back-to-top";

const linkClasses = "text-body text-muted transition-colors hover:text-ink";

/** "A Mantitup product", with the maker's name linking to its site. */
function MadeBy() {
  const [before, after = ""] = footer.madeBy.split("{maker}");
  return (
    <>
      {before}
      <a
        href={site.maker.url}
        target="_blank"
        rel="noreferrer"
        className="font-semibold text-ink-soft underline decoration-border-strong underline-offset-4 transition-colors hover:text-ink hover:decoration-accent"
      >
        {site.maker.name}
      </a>
      {after}
    </>
  );
}

export function SiteFooter() {
  return (
    <footer className="mt-8 overflow-hidden">
      <Container>
        <div className="grid gap-14 border-t border-border pt-16 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] lg:gap-10">
          <div className="max-w-md">
            <p className="font-display text-[28px] font-semibold leading-[1.15] text-ink">
              {footer.title}
            </p>
            <p className="mt-4 text-body text-muted">{footer.note}</p>
            <div className="mt-7 flex flex-wrap gap-3">
              <ButtonLink href={footer.start.href}>
                {footer.start.label}
              </ButtonLink>
              <ButtonLink
                href={footer.github.href}
                external
                variant="secondary"
                trailingIcon={<ArrowRightUpIcon size={16} aria-hidden />}
              >
                {footer.github.label}
              </ButtonLink>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-4">
            {footerGroups.map((group) => (
              <div key={group.title}>
                <h2 className="font-mono text-code font-normal uppercase text-subtle">{group.title}</h2>
                <ul className="mt-5 space-y-3">
                  {group.links.map((link) => (
                    <li key={link.href}>
                      {link.external || link.outside ? (
                        <a href={link.href} {...(link.external ? { target: "_blank", rel: "noreferrer" } : {})} className={linkClasses}>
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
          {footer.wordmark}<span className="text-accent">.</span>
          <FooterSketches />
        </p>

        <div className="flex flex-col gap-4 border-t border-border py-6 text-body-sm text-muted sm:flex-row sm:items-center sm:justify-between">
          <p>
            {fill(footer.copyright, {
              year: new Date().getFullYear(),
              name: site.name,
              license: site.license,
            })}
            {" · "}
            <MadeBy />
          </p>
          <BackToTop className="-ml-3 self-start sm:ml-0 sm:self-auto" />
        </div>
      </Container>
    </footer>
  );
}
