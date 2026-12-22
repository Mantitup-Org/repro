import { formatMoney } from "./money.js";
import { totals } from "./totals.js";

export function line(order) {
  const { discount, total } = totals(order);
  const saved = discount > 0 ? ` (saved ${formatMoney(discount)})` : "";
  return `${order.id} ${order.customer.padEnd(8)} ${formatMoney(total)}${saved}`;
}

export function report(orders) {
  return ["Orders", "------", ...orders.map(line)].join("\n");
}
