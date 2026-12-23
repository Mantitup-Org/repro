import { installMethods } from "@/data/install";
import { CodeBlock } from "@/components/ui/code-block";

/** Every way to install Repro, from `installMethods` in the data folder. */
export function InstallMethods() {
  return (
    <div className="space-y-12">
      {installMethods.map((method) => (
        <section key={method.id} id={method.id} className="scroll-mt-24">
          <h2 className="text-headline-mobile">{method.title}</h2>
          <p className="mt-2 text-muted">{method.description}</p>
          <CodeBlock code={method.commands.join("\n")} language="sh" className="mb-0" />
        </section>
      ))}
    </div>
  );
}
