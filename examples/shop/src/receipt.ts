import type { Cart } from "./cart.js";
import { formatMoney } from "./money.js";

export function printReceipt(cart: Cart): string {
  const lines = ["Corner Shop", "-----------"];
  lines.push("Total: " + formatMoney(cart.total()));
  return lines.join("\n");
}
