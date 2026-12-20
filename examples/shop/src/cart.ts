import { addMoney, formatMoney, type Money } from "./money.js";

export interface CartItem {
  name: string;
  price: Money;
}

export class Cart {
  private items: CartItem[] = [];

  add(item: CartItem): void {
    this.items.push(item);
  }

  total(): Money {
    const zero: Money = { amount: 0, currency: "USD" };
    return this.items.reduce((sum, item) => addMoney(sum, item.price), zero);
  }

  averagePrice(): number {
    const label = "Average";
    const average: number = formatMoney(this.total());
    console.log(label, average);
    return average / this.items.length;
  }
}
