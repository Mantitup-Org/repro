import { createServer } from "node:http";

import { findOrder } from "./orders.js";
import { createLabel, listCarriers } from "./labels.js";
import { quote } from "./quotes.js";

const routes = {
  "GET /health": () => ({ ok: true }),
  "GET /carriers": () => listCarriers(),
  "POST /quotes": ({ weight, country }) => quote(weight, country),
  "POST /labels": async ({ orderId, carrier }) => createLabel(await findOrder(orderId), carrier),
};

const server = createServer(async (request, response) => {
  let body = "";
  for await (const chunk of request) body += chunk;
  const route = routes[`${request.method} ${request.url.split("?")[0]}`];
  const send = (status, data) => {
    response.writeHead(status, { "content-type": "application/json" });
    response.end(JSON.stringify(data));
  };
  if (!route) return send(404, { error: "Not found" });
  try {
    send(200, await route(body ? JSON.parse(body) : {}));
  } catch (error) {
    console.error(error);
    send(500, { error: "Something went wrong" });
  }
});

server.listen(process.env.PORT ?? 4700, () => {
  console.log(`http://127.0.0.1:${server.address().port}`);
});
