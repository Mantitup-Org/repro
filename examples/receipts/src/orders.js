import { call } from "./client.js";

export async function listOrders({ token }) {
  const { data } = await call("GET", "/orders", { token });
  return data;
}

export async function getOrder({ token }, id) {
  const { data } = await call("GET", `/orders/${id}`, { token });
  return data;
}
