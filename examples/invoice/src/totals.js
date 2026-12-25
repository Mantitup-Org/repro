import { discountRate } from "./discounts.js";
import { taxRate } from "./tax.js";

function lineTotal(line) {
  return line.price * Number(line.quantity);
}

export function totals(lines, customer) {
  let subtotal = 0;
  for (const line of lines) {
    subtotal += lineTotal(line);
  }
  subtotal -= subtotal * discountRate(lines.length);
  const tax = subtotal * taxRate(customer.country);
  return { subtotal, tax, total: subtotal + tax };
}
