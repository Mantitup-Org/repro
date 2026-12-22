import { installMethods } from "@/data/install";
import { installPage } from "@/data/pages";
import { Badge } from "@/components/ui/badge";
import { CodeBlock } from "@/components/ui/code-block";

/** Every way to install Repro, from `installMethods` in the data folder. */
export function InstallMethods() {
  return (
    <div className="space-y-12">
      {installMethods.map((method) => (
        <section key={method.id} id={method.id} className="scroll-mt-24">
          <div className="flex flex-wrap items-center gap-3">
            <h2 className="text-headline-mobile">{method.title}</h2>
            {method.available ? (
              <Badge tone="accent">{installPage.available}</Badge>
            ) : (
              <Badge>{installPage.planned}</Badge>
            )}
          </div>
          <p className="mt-2 text-muted">{method.description}</p>
          <CodeBlock
            code={method.commands.join("\n")}
            language="sh"
            className={method.available ? "mb-0" : "mb-0 opacity-60"}
          />
        </section>
      ))}
    </div>
  );
}
