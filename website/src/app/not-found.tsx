import { ButtonLink } from "@/components/ui/button";
import { Container } from "@/components/ui/container";
import { Eyebrow } from "@/components/ui/section-heading";
import { notFoundPage } from "@/data/pages";

export default function NotFound() {
  return (
    <Container className="flex flex-col items-start py-24 sm:py-32">
      <Eyebrow>{notFoundPage.eyebrow}</Eyebrow>
      <h1 className="mt-4 text-display-mobile sm:text-display">{notFoundPage.title}</h1>
      <p className="mt-5 max-w-xl text-body-lg text-muted">{notFoundPage.intro}</p>
      <div className="mt-8 flex gap-3">
        {notFoundPage.links.map((link, index) => (
          <ButtonLink key={link.href} href={link.href} variant={index === 0 ? "primary" : "secondary"}>
            {link.label}
          </ButtonLink>
        ))}
      </div>
    </Container>
  );
}
