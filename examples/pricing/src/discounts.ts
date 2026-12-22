import { percentOf, type Cents } from "./money";

export interface Discount {
  code: string;
  percent: number;
  minimum: Cents;
}

export const discounts: Discount[] = [
  { code: "TEN", percent: 10, minimum: 0 },
  { code: "BIG", percent: 15, minimum: 5000 },
];

export function discountFor(code: string | undefined, subtotal: Cents): Cents {
  const discount = discounts.find((d) => d.code === code);
  if (!discount || subtotal < discount.minimum) {
    return 0;
  }
  // Customers should never pay a fraction of a cent more than advertised.
  return Math.floor((subtotal * discount.percent) / 100);
}
