import { CheckIcon, MinusIcon } from "@solar-icons/react/linear";

import { Badge } from "@/components/ui/badge";
import { Container } from "@/components/ui/container";
import { Eyebrow } from "@/components/ui/section-heading";
import type { CompareCopy, FeatureGroup } from "@/types/pricing";

/** The table's place on the page, for links to it. */
export const compareId = "compare";

function Mark({ on, compare }: { on: boolean; compare: CompareCopy }) {
  return (
    <span className="flex justify-center">
      {on ? (
        <CheckIcon size={18} aria-hidden className="rounded-full bg-accent p-0.5 text-on-accent" />
      ) : (
        <MinusIcon size={18} aria-hidden className="text-muted" />
      )}
      <span className="sr-only">{on ? compare.included : compare.notIncluded}</span>
    </span>
  );
}

export function Comparison({ compare, groups }: { compare: CompareCopy; groups: FeatureGroup[] }) {
  return (
    <section id={compareId} aria-labelledby="compare-title" className="py-16 sm:py-24">
      <Container>
        <div className="card-scale group/comparison mx-auto max-w-[calc(60*var(--card-unit))]">
          <div className="mb-5 flex flex-col items-start gap-3 sm:mb-9 sm:flex-row sm:items-end sm:justify-between">
            <div>
              <Eyebrow>{compare.eyebrow}</Eyebrow>
              <h2 id="compare-title" className="mt-3 text-display-mobile sm:text-display">{compare.title}</h2>
            </div>
            <label className="relative flex min-h-11 cursor-pointer items-center gap-2.5 text-label">
              <input type="checkbox" role="switch" aria-controls="features" className="peer absolute inset-0 size-full cursor-pointer opacity-0" />
              <span
                aria-hidden
                className="flex h-5 w-9 items-center rounded-full bg-muted p-0.5 transition-colors after:size-4 after:rounded-full after:bg-white after:transition-transform peer-checked:bg-accent peer-checked:after:translate-x-4 peer-checked:after:bg-on-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent dark:peer-not-checked:bg-border-strong"
              />
              {compare.differences}
            </label>
          </div>
          <table
            id="features"
            aria-labelledby="compare-title"
            className="w-full table-fixed border-separate border-spacing-0 text-left text-body-sm sm:text-body"
          >
            <thead className="sticky top-[var(--header-height)] z-10 bg-canvas transition-[top] duration-300 header-hidden:top-0">
              <tr className="text-label-lg">
                <th scope="col" className="border-b border-border-strong py-4 font-semibold">{compare.columns.feature}</th>
                <th scope="col" className="w-[18%] border-b border-border-strong py-4 text-center font-semibold">{compare.columns.free}</th>
                <th scope="col" className="w-[18%] border-b border-border-strong py-4 text-center font-semibold">{compare.columns.pro}</th>
              </tr>
            </thead>
            {groups.map((group) => (
              <tbody key={group.title}>
                <tr className={group.rows.every((row) => row.free === row.pro) ? "group-has-checked/comparison:hidden" : undefined}>
                  <th scope="rowgroup" colSpan={3} className="border-b border-border pb-3 pt-7">
                    <span className="flex flex-wrap items-center gap-2.5">
                      <span className="font-mono text-code uppercase text-muted">{group.title}</span>
                      {group.soon && <Badge tone="accent">{compare.soon}</Badge>}
                    </span>
                  </th>
                </tr>
                {group.rows.map((row) => (
                  <tr
                    key={row.name}
                    data-same={row.free === row.pro || undefined}
                    className="transition-colors group-has-checked/comparison:data-same:hidden hover:bg-panel/50 [&>*]:border-b [&>*]:border-border"
                  >
                    <th scope="row" className="py-3 pr-2 font-normal text-ink-soft">{row.name}</th>
                    <td><Mark on={row.free} compare={compare} /></td>
                    <td className="text-center">
                      {row.soon ? (
                        <Badge tone="accent" className="max-sm:h-auto max-sm:whitespace-normal max-sm:rounded-lg max-sm:px-1.5 max-sm:py-1 max-sm:leading-tight">
                          {compare.soon}
                        </Badge>
                      ) : (
                        <Mark on={row.pro} compare={compare} />
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            ))}
          </table>
        </div>
      </Container>
    </section>
  );
}
