import { percentOf, type Cents } from "./money";

export const TAX_PERCENT = 8;

export function taxOn(cents: Cents): Cents {
  return percentOf(cents, TAX_PERCENT);
}
