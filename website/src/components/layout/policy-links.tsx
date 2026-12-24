/** The private repository serves these pages, so they are plain links, not Next.js ones. */
export const policyLinks = [
  { href: "/privacy", title: "Privacy policy" },
  { href: "/terms", title: "Terms and conditions" },
  { href: "/payment-policy", title: "Payments and refunds" },
] as const;

export function PolicyLinks() {
  return (
    <nav aria-label="Policies" className="flex flex-wrap gap-x-5 gap-y-2 text-body-sm text-muted">
      {policyLinks.map(({ href, title }) => (
        <a key={href} href={href} className="transition-colors hover:text-ink hover:underline hover:decoration-accent hover:underline-offset-4">
          {title}
        </a>
      ))}
    </nav>
  );
}
