import { find } from "./catalog";
import { discountFor } from "./discounts";
import type { Cents } from "./money";
import { taxOn } from "./tax";

export interface Line {
  sku: string;
  quantity: number;
}

export interface Totals {
  subtotal: Cents;
  discount: Cents;
  tax: Cents;
  total: Cents;
}

export function totals(lines: Line[], code?: string): Totals {
  const subtotal = lines.reduce((sum, line) => sum + find(line.sku).price * line.quantity, 0);
  const discount = discountFor(code, subtotal);
  const ratio = subtotal === 0 ? 0 : (subtotal - discount) / subtotal;
  const taxable = lines
    .map((line) => find(line.sku))
    .filter((product) => product.taxable)
    .reduce((sum, product) => sum + product.price, 0);
  const tax = taxOn(Math.round(taxable * ratio));
  return { subtotal, discount, tax, total: subtotal - discount + tax };
}
