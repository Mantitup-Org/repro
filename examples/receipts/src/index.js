import { login } from "./session.js";
import { getOrder, listOrders } from "./orders.js";
import { sendReceipt } from "./receipts.js";
import { note } from "./log.js";

const session = await login("shop", "correct-horse-battery");
const orders = await listOrders(session);
note(`${orders.length} orders today`);

for (const { id } of orders) {
  const order = await getOrder(session, id);
  const sent = await sendReceipt(session, order);
  note(`Order ${order.id}: ${sent.ok ? "receipt sent" : "no receipt"}`);
}
