import Image from "next/image";

export function ExamplePicker({ python, onChange }: { python: boolean; onChange: (python: boolean) => void }) {
  return (
    <div role="group" aria-label="Example language" className="flex w-fit rounded-full border border-border bg-surface p-1 text-ink">
      {["Python", "TypeScript"].map((language) => (
        <button
          type="button"
          key={language}
          aria-pressed={python === (language === "Python")}
          onClick={() => onChange(language === "Python")}
          className="flex items-center gap-2 rounded-full px-3 py-2 text-label transition-colors hover:bg-panel aria-pressed:bg-panel aria-pressed:shadow-sm"
        >
          <Image src={`/languages/${language.toLowerCase()}.svg`} alt="" width={18} height={18} unoptimized />
          {language}
        </button>
      ))}
    </div>
  );
}
