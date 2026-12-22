import { config } from "./config.js";
import { discountFor } from "./discounts.js";
import { sum } from "./money.js";

export function subtotal(order) {
  return sum(order.lines.map((line) => line.cents * line.quantity));
}

export function shipping(amount) {
  return amount >= config.freeShippingFrom ? 0 : config.shippingCents;
}

export function totals(order) {
  const before = subtotal(order);
  const discount = discountFor(order, before);
  const net = before - discount;
  const tax = Math.round(net * config.taxRate);
  return { before, discount, tax, shipping: shipping(net), total: net + tax + shipping(net) };
}
