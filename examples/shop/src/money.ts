export type Currency = "USD" | "EUR";

export interface Money {
  amount: number;
  currency: Currency;
}

export function formatMoney(money: Money): string {
  const symbol = money.currency === "USD" ? "$" : "€";
  return symbol + money.amount.toFixed(2);
}

export function addMoney(left: Money, right: Money): Money {
  return { amount: left.amount + right.amount, currency: left.currency };
}
