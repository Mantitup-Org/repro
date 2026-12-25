// A small stand-in for a real API, for the receipts example.
//
//   node examples/receipts-api.mjs [port]
import { createServer } from "node:http";

const orders = {
  4: { id: 4, amount: "12.50", customer: { name: "Mina", email: "mina@example.com" } },
  5: { id: 5, amount: "80.00", customer: { name: "Tom", email: null } },
};

const server = createServer(async (request, response) => {
  let body = "";
  for await (const chunk of request) body += chunk;
  const [status, answer] = reply(request, body);
  response.writeHead(status, { "content-type": "application/json", "set-cookie": "session=cookie-of-this-visit" });
  response.end(JSON.stringify(answer));
});

function reply({ method, url, headers }, body) {
  if (method === "POST" && url === "/login") return [200, { accessToken: "token-of-this-visit" }];
  if (headers.authorization !== "Bearer token-of-this-visit") return [401, { error: "Sign in first" }];
  if (method === "GET" && url === "/orders") return [200, Object.values(orders)];
  const order = orders[url.split("/")[2]];
  if (method === "GET" && order) return [200, order];
  if (method === "POST" && url === "/receipts") {
    const { amount } = JSON.parse(body);
    if (typeof amount !== "number") return [500, { error: "amount.toFixed is not a function" }];
    return [201, { sent: true }];
  }
  return [404, { error: "Not found" }];
}

server.listen(Number(process.argv[2] ?? 4600), "127.0.0.1", () => {
  console.log(`http://127.0.0.1:${server.address().port}`);
});
