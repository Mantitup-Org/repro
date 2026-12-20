import { Cart } from "./cart.js";
import { printReceipt } from "./receipt.js";

const cart = new Cart();
cart.add({ name: "tea", price: { amount: 4.5, currency: "USD" } });
console.log(printReceipt(cart));
