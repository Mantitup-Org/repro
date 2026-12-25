// Reports the errors that happen in a website's visitors' browsers.
//
//   import { watch } from "@mantitup/repro/browser";
//   watch({ key: "rpb_..." });
//
// or, without a bundler:
//
//   <script async src="https://repro.mantitup.tech/catch.js" data-key="rpb_..."></script>
//
// It sends the error, the kind of page, the browser and the last few steps,
// such as "click button Pay". It never reads what people type, cookies,
// storage, the text of the page or the answers of requests.

const STEPS = 10;
const MAX_ERRORS = 10; // different ones, for each page load
const MINUTE = 60_000;
const SECRETS = [/\beyJ[\w-]+\.[\w-]+\.[\w-]*/g, /\bBearer\s+[\w.~+/=-]{8,}/gi, /\b(?:[spr]k_(?:live|test)_|sk-|gh[pousr]_)[\w-]{10,}/g];
/** These say nothing about the site: scripts of another site, and a harmless notice of the browser. */
const NOISE = /^(\w*Error: )?(Script error\.?$|ResizeObserver loop)/;

let give;

/** For errors the site handles by itself. */
export function report(error) {
  give?.(error);
}

/**
 * Start watching. `hidePaths` lists starts of addresses with something private
 * after them, such as "/share/". `onError` sees each report before it is sent,
 * and drops it by returning false. Without a key, nothing is sent.
 */
export function watch({ key, url = "https://repro.mantitup.tech", hidePaths = [], onError } = {}) {
  if (typeof window === "undefined" || give) return;
  const { fetch } = window;
  const seen = new WeakSet();
  const counts = new Map();
  const waiting = new Map();
  const steps = [];
  let timer;
  let lastSent = 0;
  let lastPage;

  const hideText = (text) => SECRETS.reduce((hidden, pattern) => hidden.replace(pattern, "REDACTED"), text)
    // What follows the question mark in an address is often private.
    .replace(/(https?:\/\/[^\s?'"()]+)\?[^\s'")]*/g, "$1");

  /** `/orders/:id` for `/orders/1042`, so that no number, name or key of a visitor leaves the page. */
  function pattern(address) {
    let path;
    try {
      path = new URL(address, location.href).pathname;
    } catch {
      return "";
    }
    const start = hidePaths.find((start) => path.startsWith(start) && path.length > start.length);
    const shown = start ? `${start.replace(/\/$/, "")}/:id` : path;
    return shown.split("/").map((part) => (/\d|%|@/.test(part) || part.length > 24 ? ":id" : part)).join("/");
  }

  // ---- What the visitor did ------------------------------------------------

  function step(what) {
    const page = pattern(location.href);
    if (page !== lastPage) add(`open ${lastPage = page}`);
    add(what);
  }

  function add(what) {
    // Clicking the same thing five times is one step.
    const last = steps.at(-1);
    if (last?.what === what) last.times++;
    else steps.push({ what, times: 1 });
    if (steps.length > STEPS) steps.shift();
  }

  const mask = (text) => text.trim().replace(/\s+/g, " ").replace(/\d+/g, "#").slice(0, 40);

  function describe(target) {
    const element = target.closest?.("button, a, input, select, textarea, summary, label, form, [role=button]") ?? target;
    if (element.closest?.("[data-repro-hide]")) return "something hidden";
    const tag = element.localName ?? "page";
    const name = element.getAttribute?.("data-testid") || element.getAttribute?.("name") || element.id;
    // Only the text of buttons. Other text can be about a person.
    const label = tag === "button" || element.getAttribute?.("role") === "button" ? mask(element.textContent ?? "") : "";
    return [tag, label ? `"${label}"` : name ? `#${mask(name)}` : ""].filter(Boolean).join(" ");
  }

  const quietly = (work) => (...args) => {
    try {
      work(...args);
    } catch {
      // Watching must never break the site.
    }
  };
  for (const [event, word] of [["click", "click"], ["change", "fill in"], ["submit", "submit"]]) {
    document.addEventListener(event, quietly(({ target }) => step(`${word} ${describe(target)}`)), { capture: true, passive: true });
  }

  // Requests that failed often explain the error after them.
  const failed = quietly((method, address, status) => step(`${String(method).toUpperCase()} ${pattern(address)} ${status || "failed"}`));
  if (fetch) {
    window.fetch = function (input, options) {
      const asked = () => [options?.method ?? input?.method ?? "GET", input?.url ?? input];
      // The page gets this promise, so a failure that it does not handle still counts as one.
      return fetch.apply(this, arguments).then((answer) => {
        if (answer.status >= 400) failed(...asked(), answer.status);
        return answer;
      }, (error) => {
        failed(...asked());
        throw error;
      });
    };
  }
  const { open } = XMLHttpRequest.prototype;
  XMLHttpRequest.prototype.open = function (method, address) {
    this.addEventListener("loadend", () => (this.status >= 400 || !this.status) && failed(method, address, this.status));
    return open.apply(this, arguments);
  };

  // ---- Errors --------------------------------------------------------------

  const FRAME = /^\s*(?:at (?:async )?(?:(.+?) \()?|(.*?)@)((?:https?|file|blob|[\w-]+-extension):\/\/[^\s)]+?):(\d+):(\d+)\)?$/m;

  function placeOf(error, event) {
    const [, chrome, other, file, line, column] = FRAME.exec(error?.stack ?? "") ?? [];
    const address = file ?? event?.filename;
    if (!address) return {};
    if (/^[\w-]+-extension:/.test(address)) return { foreign: true };
    const { pathname } = new URL(address, location.href);
    const name = /\.[cm]?[jt]sx?$/.test(pathname) ? pathname.slice(1) : "a script in the page";
    const place = `${name}:${line ?? event.lineno}:${column ?? event.colno}`;
    const caller = chrome ?? other;
    return { where: caller ? `${caller} (${place})` : place };
  }

  /** Ten hexadecimal digits that are the same for the same text. */
  function fingerprint(text) {
    let a = 0xdeadbeef;
    let b = 0x41c6ce57;
    for (const letter of text) {
      a = Math.imul(a ^ letter.codePointAt(0), 2654435761);
      b = Math.imul(b ^ letter.codePointAt(0), 1597334677);
    }
    a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909);
    b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909);
    return ((b >>> 0).toString(16).padStart(8, "0") + (a >>> 0).toString(16).padStart(8, "0")).slice(-10);
  }

  function browserName() {
    const { userAgent } = navigator;
    for (const [name, pattern] of [["Edge", /Edg\w*\/(\d+)/], ["Opera", /OPR\/(\d+)/], ["Firefox", /(?:Firefox|FxiOS)\/(\d+)/],
      ["Chrome", /(?:Chrome|CriOS)\/(\d+)/], ["Safari", /Version\/(\d+).*Safari/]]) {
      const version = pattern.exec(userAgent)?.[1];
      if (version) return `${name} ${version}`;
    }
    return undefined;
  }

  const note = quietly((error, event) => {
    const isObject = error !== null && typeof error === "object";
    // The same one often comes twice: printed, and then thrown again.
    if (isObject && seen.has(error)) return;
    if (isObject) seen.add(error);
    // The visitor left, or the site changed its mind.
    if (error?.name === "AbortError") return;
    const message = isObject ? error.message ?? "an object was thrown" : String(error ?? event?.message);
    const text = hideText(`${(isObject && error.name) || "Error"}: ${message}`).slice(0, 2000);
    const { where, foreign } = placeOf(error, event);
    if (foreign || NOISE.test(text)) return;
    const id = fingerprint(text.replace(/\d+/g, "#"));
    if (!counts.has(id) && counts.size >= MAX_ERRORS) return;
    counts.set(id, (counts.get(id) ?? 0) + 1);
    const page = pattern(location.href);
    const last = steps.map(({ what, times }) => (times > 1 ? `${what} (${times} times)` : what));
    const found = { id, text, where, route: page, browser: browserName(), steps: last, count: (waiting.get(id)?.count ?? 0) + 1 };
    if (onError?.(found) === false || !key) return;
    waiting.set(id, found);
    // The first goes out at once, and the rest together once a minute.
    timer ??= setTimeout(send, Math.max(1000, lastSent + MINUTE - Date.now()));
  });

  function send() {
    clearTimeout(timer);
    timer = undefined;
    if (!waiting.size || !fetch) return;
    lastSent = Date.now();
    const body = JSON.stringify({ key, errors: [...waiting.values()] });
    waiting.clear();
    // Sent as plain text, so that the browser does not have to ask first.
    fetch.call(window, `${url}/api/d/browser`, { method: "POST", body, keepalive: true, credentials: "omit", referrerPolicy: "origin" }).then(({ status }) => {
      if (status === 401) console.warn(`[repro] This key is not valid for ${location.origin}`);
    }, () => {});
  }

  give = (error) => note(error);
  // Resources that do not load come here too, without `message`.
  addEventListener("error", (event) => event.message !== undefined && note(event.error, event));
  addEventListener("unhandledrejection", (event) => note(event.reason));
  addEventListener("pagehide", send);
  document.addEventListener("visibilitychange", () => document.visibilityState === "hidden" && send());
  // React, Vue and others print the errors they catch.
  const { error: print } = console;
  console.error = function (...args) {
    const error = args.find((arg) => arg instanceof Error);
    if (error) note(error);
    return print.apply(this, args);
  };
}
