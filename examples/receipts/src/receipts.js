import { call } from "./client.js";
import { greeting } from "./text.js";

export function sendReceipt({ token }, order) {
  const body = {
    to: address(order.customer),
    text: greeting(order.customer.name),
    amount: order.amount,
  };
  return call("POST", "/receipts", { token, body });
}

function address(customer) {
  return customer.email.trim().toLowerCase();
}
