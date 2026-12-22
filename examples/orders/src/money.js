import { config } from "./config.js";

const formatter = new Intl.NumberFormat(config.locale, {
  style: "currency",
  currency: config.currency,
});

export function formatMoney(cents) {
  return formatter.format(cents / 100);
}

export function sum(values) {
  return values.reduce((total, value) => total + value, 0);
}
