import { customer, lines } from "./data.js";
import { totals } from "./totals.js";
import { heading, money, row } from "./format.js";
import { dueDate } from "./dates.js";

console.log(heading(`Invoice for ${customer.name}`));
for (const line of lines) {
  console.log(row(line.name, money(line.price)));
}

const { subtotal, tax, total } = totals(lines, customer);
console.log(row("Subtotal", money(subtotal)));
console.log(row("Tax", money(tax)));
console.log(row("Total", money(total)));
console.log(`Pay before ${dueDate("2026-03-01", customer.terms)}`);
