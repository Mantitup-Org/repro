// Checks npm/repro/browser.mjs with a pretend page. Run by browser.rs.
import assert from "node:assert/strict";

const listeners = {};
const listen = (name, work) => (listeners[name] ??= []).push(work);
const fire = (name, event = {}) => listeners[name].forEach((work) => work(event));

const sent = [];
const answers = { "/api/pay/77": 503 };
const printed = [];
console.error = (...args) => printed.push(args);
Object.assign(globalThis, {
  window: globalThis,
  addEventListener: listen,
  document: { addEventListener: listen, visibilityState: "visible" },
  location: new URL("https://shop.example/orders/1042?email=ada@example.com"),
  XMLHttpRequest: class {
    open() {}
    addEventListener(_name, work) {
      this.done = work;
    }
  },
  fetch: async (url, options) => {
    if (String(url).endsWith("/api/d/browser")) sent.push({ url, ...options, body: JSON.parse(options.body) });
    if (url === "/offline") throw new TypeError("Failed to fetch");
    return { status: answers[url] ?? 204 };
  },
});
Object.defineProperty(globalThis, "navigator", {
  value: { userAgent: "Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36" },
});

function element(localName, { text = "", hidden = false, ...attributes } = {}) {
  return {
    localName,
    id: attributes.id ?? "",
    textContent: text,
    value: "typed by the visitor",
    getAttribute: (name) => attributes[name] ?? null,
    closest(selector) {
      return selector === "[data-repro-hide]" ? (hidden ? this : null) : this;
    },
  };
}
const thrown = (message, place = "at pay (https://shop.example/assets/app-3f9.js:2:314)", type = TypeError) =>
  Object.assign(new type(message), { stack: `${type.name}: ${message}\n    ${place}` });

const { report, watch } = await import("../npm/repro/browser.mjs");
const seen = [];
report(new Error("before watching")); // Does nothing.
watch({
  key: "rpb_test",
  url: "https://cloud.example",
  hidePaths: ["/share/"],
  onError: (error) => void seen.push(error) ?? !error.text.includes("drop me"),
});
watch({ key: "rpb_twice" });

// What the visitor did, without anything they typed or that is about them.
fire("click", { target: element("button", { text: " Pay  $120 " }) });
fire("click", { target: element("button", { text: "Pay $120" }) });
fire("change", { target: element("input", { name: "email", type: "email" }) });
fire("click", { target: element("a", { text: "Ada Lovelace", id: "profile" }) });
fire("click", { target: element("button", { text: "private", hidden: true }) });
assert.equal((await fetch("/api/pay/77", { method: "post" })).status, 503);
await assert.rejects(fetch("/offline"), /Failed to fetch/);
const old = new XMLHttpRequest();
old.open("GET", "https://api.example/users/ada@example.com?token=1");
old.status = 404;
old.done();

const first = thrown("Cannot read 'total' of undefined, see https://a.example/x?key=1 with Bearer abcdefgh12345");
fire("error", { message: "x", error: first });
fire("error", { message: "x", error: first }); // The same one again.
assert.equal(seen.length, 1);
assert.deepEqual({ ...seen[0], id: "" }, {
  id: "",
  text: "TypeError: Cannot read 'total' of undefined, see https://a.example/x with REDACTED",
  where: "pay (assets/app-3f9.js:2:314)",
  route: "/orders/:id",
  browser: "Chrome 149",
  steps: [
    "open /orders/:id",
    'click button "Pay $#" (2 times)',
    "fill in input #email",
    "click a #profile",
    "click something hidden",
    "POST /api/pay/:id 503",
    "GET /offline failed",
    "GET /users/:id 404",
  ],
  count: 1,
});
assert.match(seen[0].id, /^[0-9a-f]{10}$/);

// Not about this site, or not an error.
fire("error", { message: undefined }); // An image that did not load.
fire("error", { message: "Script error.", error: null });
fire("error", { message: "ResizeObserver loop completed with undelivered notifications.", error: null });
fire("error", { message: "x", error: thrown("wallet", "at x (chrome-extension://abc/content.js:1:2)") });
fire("unhandledrejection", { reason: Object.assign(thrown("left"), { name: "AbortError" }) });
console.error("just a message");
assert.equal(seen.length, 1);

// Other ways to fail. Firefox and Safari write stacks differently.
fire("unhandledrejection", { reason: thrown("Order 7 is gone", "pay@https://shop.example/app.js:3:4") });
fire("unhandledrejection", { reason: "just text" });
console.error("React says", thrown("in a component"));
location.pathname = "/share/secretname";
fire("error", { message: "Unexpected token", filename: "https://shop.example/share/secretname", lineno: 3, colno: 9 });
report(thrown("drop me"));
assert.deepEqual(seen.slice(1).map(({ text, where, route }) => [text, where, route]), [
  ["TypeError: Order 7 is gone", "pay (app.js:3:4)", "/orders/:id"],
  ["Error: just text", undefined, "/orders/:id"],
  ["TypeError: in a component", "pay (assets/app-3f9.js:2:314)", "/orders/:id"],
  ["Error: Unexpected token", "a script in the page:3:9", "/share/:id"],
  ["TypeError: drop me", "pay (assets/app-3f9.js:2:314)", "/share/:id"],
]);
assert.equal(printed.length, 2, "the page's own messages are still printed");

// Everything goes out when the visitor leaves.
fire("unhandledrejection", { reason: thrown("Order 8 is gone") });
assert.equal(sent.length, 0);
fire("pagehide");
assert.equal(sent.length, 1);
const [{ url, method, credentials, keepalive, headers, body }] = sent;
assert.deepEqual([url, method, credentials, keepalive, headers], ["https://cloud.example/api/d/browser", "POST", "omit", true, undefined]);
assert.equal(body.key, "rpb_test");
assert.deepEqual(body.errors.map(({ count }) => count), [1, 2, 1, 1, 1], "only the number differed");
assert.ok(!/drop me|typed by|Ada|secretname|ada@/.test(JSON.stringify(body)));

// A page that fails over and over reports ten different errors, and no more. Six were above.
for (const word of "abcdefghijklmnop") report(thrown(word));
fire("pagehide");
assert.equal(sent[1].body.errors.length, 4);
fire("pagehide");
assert.equal(sent.length, 2);
