// Catches the errors of a Node.js app and saves what Repro needs to show them
// again on another computer.
//
//   node --require @mantitup/repro/catch server.js
//
// When a request ends with a 5xx status, or the app crashes, this writes the
// error, the request and the API answers the app got to `.repro/crashes`.
// Passwords, tokens and cookies are replaced first. Then
//
//   npx @mantitup/repro crash .
//
// lists what was caught. Nothing leaves the computer unless REPRO_KEY is set.
// With it, a summary of each error goes to Repro Cloud, and REPRO_SEND=replay
// also sends the request and the API answers.
//
// It only watches: the app's own requests and answers are not changed.
"use strict";

const REPORT = Symbol.for("repro.report");

/** For errors the app handles by itself: `require("@mantitup/repro/catch").report(error)`. */
exports.report = (error) => globalThis[REPORT]?.(error);

// While Repro replays a crash, its own recorder is loaded instead.
const replaying = process.env.REPRO_API_LOG || process.env.REPRO_API_SHOW;
const started = Symbol.for("repro.catch");
if (!replaying && !globalThis[started] && !/^(npm|npx|pnpm|yarn)(-cli)?(\.c?js)?$/.test(require("node:path").basename(process.argv[1] ?? ""))) {
  globalThis[started] = true;
  start(require("./lib/api.cjs"));
}

function start(api) {
  const { AsyncLocalStorage } = require("node:async_hooks");
  const { createHash } = require("node:crypto");
  const { errorMonitor } = require("node:events");
  const fs = require("node:fs");
  const http = require("node:http");
  const https = require("node:https");
  const net = require("node:net");
  const path = require("node:path");
  const { pathToFileURL } = require("node:url");

  /** A larger body or a longer list is left out, so that a busy server keeps its memory. */
  const MAX_BODY = 256 * 1024;
  const MAX_ANSWERS = 200;
  const MAX_FILES = 50;
  const MINUTE = 60_000;

  const folder = path.resolve(process.env.REPRO_DIR ?? ".repro", "crashes");
  const key = process.env.REPRO_KEY;
  const cloud = (process.env.REPRO_CLOUD_URL || "https://repro.mantitup.tech").replace(/\/$/, "");
  const realFetch = globalThis.fetch;

  /** What happened during one request to this app. */
  const during = new AsyncLocalStorage();
  const active = new Set();
  /** Outside of any request, for scripts and background work. */
  const outside = { answers: [], missing: [] };
  /** What the app asked for while it started. It asks again when it starts to show an error. */
  const early = [];
  const MAX_EARLY = 50;
  let serving = false;

  /** Collects a body up to the limit. */
  class Body {
    chunks = [];
    size = 0;
    add(chunk, encoding) {
      if (chunk === null || chunk === undefined || typeof chunk === "function") return;
      const bytes = Buffer.from(chunk, typeof encoding === "string" ? encoding : undefined);
      this.size += bytes.length;
      if (this.size <= MAX_BODY) this.chunks.push(bytes);
      else this.chunks = [];
    }
    get whole() {
      return this.size <= MAX_BODY;
    }
    get bytes() {
      return Buffer.concat(this.chunks);
    }
  }

  /** See what a stream hands to the app, without reading ahead of it. */
  function watch(stream, body, done) {
    const { push } = stream;
    stream.push = function (chunk, ...rest) {
      if (chunk === null) done?.();
      else body.add(chunk, rest[0]);
      return push.call(this, chunk, ...rest);
    };
  }

  // ---- Requests to this app ----------------------------------------------

  const seen = new WeakSet();
  for (const server of [http.Server, https.Server]) {
    const { emit } = server.prototype;
    server.prototype.emit = function (event, incoming, outgoing, ...rest) {
      if (event !== "request" || seen.has(incoming)) return emit.call(this, event, incoming, outgoing, ...rest);
      seen.add(incoming);
      serving = true;
      const scope = { incoming, body: new Body(), answer: new Body(), answers: [], missing: [] };
      watch(incoming, scope.body);
      // The answer says what went wrong if the app prints no error.
      for (const name of ["write", "end"]) {
        const real = outgoing[name];
        outgoing[name] = function (chunk, encoding, ...others) {
          if (outgoing.statusCode >= 500) scope.answer.add(chunk, encoding);
          return real.call(this, chunk, encoding, ...others);
        };
      }
      active.add(scope);
      outgoing.on("close", () => active.delete(scope));
      outgoing.on("finish", () => {
        // An error can be printed just after the answer.
        if (outgoing.statusCode >= 500 || scope.reported) settled(scope).then(() => save(scope, outgoing.statusCode));
      });
      return during.run(scope, () => emit.call(this, event, incoming, outgoing, ...rest));
    };
  }

  const ownPorts = new Set();
  const { listen } = net.Server.prototype;
  net.Server.prototype.listen = function (...args) {
    this.once("listening", () => {
      const port = this.address()?.port;
      if (!port) return;
      ownPorts.add(port);
      this.once("close", () => ownPorts.delete(port));
    });
    return listen.apply(this, args);
  };
  /** Its own code answers those, so there is nothing to save. */
  const isOwn = ({ hostname, port, protocol }) =>
    api.isLocal(hostname) && ownPorts.has(Number(port) || (protocol === "https:" ? 443 : 80));

  /** Wait a moment for answers that are still being read. */
  function settled({ answers }) {
    const all = Promise.all([new Promise((done) => setTimeout(done, 20)), ...answers.map(({ done }) => done)]);
    return Promise.race([all, new Promise((done) => setTimeout(done, 1000).unref())]);
  }

  // ---- Requests from this app ----------------------------------------------

  /** Keeps a place in the order the requests were sent. */
  function expect(name) {
    const scope = during.getStore() ?? outside;
    const entry = { name };
    keep(scope, entry);
    return entry;
  }

  function keep(scope, entry) {
    if (scope === outside) {
      if (!serving && early.length < MAX_EARLY) early.push(entry);
      if (scope.answers.length >= MAX_ANSWERS) scope.answers.shift();
    }
    if (scope.answers.length < MAX_ANSWERS) scope.answers.push(entry);
    else scope.missing = [`more than ${MAX_ANSWERS} requests and queries`];
  }

  async function readRequest(entry, copy) {
    const { method, url } = copy;
    const headers = [...copy.headers];
    entry.request = { method, url, headers, body: Buffer.from(await copy.arrayBuffer()) };
  }

  /** Runs before the app gets the answer, because a body can only be copied until it is read. */
  function watchAnswer(entry, response) {
    if (/event-stream/.test(response.headers.get("content-type") ?? "")) return;
    const body = new Body();
    const reader = response.clone().body?.getReader();
    // Set before the end is read: the app may crash as soon as it has the answer.
    entry.answer = {
      status: response.status, statusText: response.statusText, headers: [...response.headers],
      url: response.redirected ? response.url : undefined,
      get body() {
        return body.bytes;
      },
    };
    entry.done = readAll(entry, reader, body).catch(() => {
      delete entry.answer;
    });
  }

  async function readAll(entry, reader, body) {
    while (reader) {
      const { done, value } = await reader.read();
      if (done) return;
      body.add(value);
      if (body.whole) continue;
      delete entry.answer;
      return void reader.cancel();
    }
  }

  if (realFetch) {
    globalThis.fetch = function fetch(input, options) {
      let copy;
      try {
        const stream = options?.body && (typeof options.body.getReader === "function" || options.body[Symbol.asyncIterator]);
        copy = stream ? undefined : new Request(input instanceof Request ? input.clone() : input, options);
        if (copy && (!/^https?:/.test(copy.url) || isOwn(new URL(copy.url)))) return realFetch(input, options);
      } catch {
        // The real one explains what is wrong.
        return realFetch(input, options);
      }
      const entry = expect(copy ? `${copy.method} ${copy.url}` : `a request to ${input.url ?? input}`);
      if (!copy) return realFetch(input, options);
      readRequest(entry, copy).catch(() => {});
      return realFetch(input, options).then((response) => {
        try {
          watchAnswer(entry, response);
        } catch {
          // The app gets its answer all the same.
        }
        return response;
      }, (error) => {
        entry.answer = { error: api.describeError(error.cause ?? error) };
        throw error;
      });
    };
  }

  function watchHttp(outgoing, address) {
    const entry = expect(`${outgoing.method} ${address}`);
    const sent = new Body();
    for (const name of ["write", "end"]) {
      const real = outgoing[name];
      outgoing[name] = function (chunk, encoding, ...others) {
        sent.add(chunk, encoding);
        return real.call(this, chunk, encoding, ...others);
      };
    }
    const finish = (answer) => {
      if (!sent.whole) return;
      const headers = outgoing.getRawHeaderNames().map((name) => [name, String(outgoing.getHeader(name))]);
      Object.assign(entry, { request: { method: outgoing.method, url: address, headers, body: sent.bytes }, answer });
    };
    outgoing.on(errorMonitor, (error) => finish({ error: api.describeError(error) }));
    outgoing.prependOnceListener("response", (incoming) => {
      const body = new Body();
      watch(incoming, body, () => {
        if (!body.whole) return;
        const decode = api.DECODERS[incoming.headers["content-encoding"]];
        try {
          finish({
            status: incoming.statusCode, statusText: incoming.statusMessage, headers: api.pairs(incoming.rawHeaders),
            body: decode && body.size ? decode(body.bytes) : body.bytes,
          });
        } catch {
          // Not what its header says. The app sees the same.
        }
      });
      // Node.js throws an answer away by itself only if nobody listens.
      if (!outgoing.listenerCount("response")) incoming.resume();
    });
  }

  for (const [module, protocol] of [[http, "http:"], [https, "https:"]]) {
    const { request } = module;
    module.request = function (...args) {
      const outgoing = request.apply(this, args);
      try {
        const { options, address } = api.readOptions(protocol, [...args]);
        if (!options.socketPath && options.method !== "CONNECT" && !isOwn(new URL(address))) watchHttp(outgoing, address);
      } catch {
        // Unusual arguments. The request itself is fine.
      }
      return outgoing;
    };
    module.get = function (...args) {
      const outgoing = module.request(...args);
      outgoing.end();
      return outgoing;
    };
  }
  // ---- Questions to a database ---------------------------------------------

  /** Libraries ask for the database's types once for each connection, whichever request comes first. */
  const catalog = new Map();

  api.watchConnections(MAX_BODY, (sql, port) => {
    const entry = { name: `the database query ${sql.slice(0, 200)}`, port };
    entry.done = new Promise((done) => {
      entry.finished = entry.failed = done;
    });
    if (/\bpg_(catalog|type)\b/i.test(sql) && (catalog.size < 10 || catalog.has(sql))) {
      catalog.set(sql, entry);
      return entry;
    }
    const scope = during.getStore();
    // A query that had to wait is sent by whatever came before it, so its request can only be one of the open ones.
    if (scope && active.has(scope)) keep(scope, entry);
    else if (active.size) for (const open of active) keep(open, entry);
    else keep(outside, entry);
    return entry;
  });

  // `import { request } from "node:http"` reads a copy made earlier.
  require("node:module").syncBuiltinESMExports();

  // ---- Errors --------------------------------------------------------------

  api.noteErrors((_, error) => {
    const scope = during.getStore();
    if (scope) scope.error ??= error;
  });
  const note = globalThis[REPORT];
  globalThis[REPORT] = (error) => {
    note(error);
    const scope = during.getStore();
    if (scope) scope.reported = true;
    else save(outside, undefined, error);
  };

  process.on("uncaughtExceptionMonitor", (error) => {
    // The place in the program is often lost by now. With one request it can only be that one.
    const scope = during.getStore() ?? (active.size === 1 ? [...active][0] : outside);
    save(scope, undefined, error, process.listenerCount("uncaughtException") === 0);
  });

  // ---- Saving --------------------------------------------------------------

  /** What people type to start this app, relative to its folder. */
  function command() {
    const [, script, ...args] = process.argv;
    const quote = (text) => (/^[\w./:=@,+-]+$/.test(text) ? text : `"${text.replaceAll('"', '\\"')}"`);
    const options = process.execArgv.filter((arg, i, all) => {
      const loads = /^(-r|--require|--import)$/;
      return !/@mantitup\/repro|repro[\\/]catch/.test(arg) && !(loads.test(arg) && /@mantitup\/repro|repro[\\/]catch/.test(all[i + 1] ?? ""));
    });
    const file = path.relative(process.cwd(), script ?? "").replaceAll("\\", "/");
    return api.hideText(["node", ...[...options, file, ...args].map(quote)].join(" "));
  }

  function errorOf({ answer, incoming }, error, status) {
    if (error !== undefined) return api.describeThrown(error);
    const text = answer?.bytes.toString("utf8") ?? "";
    let message = "";
    try {
      const { message: said, error: failed } = JSON.parse(text);
      message = [said, failed?.message, failed].find((value) => typeof value === "string") ?? "";
    } catch {
      message = /<pre>([^<\n]+)/.exec(text)?.[1] ?? (text.length < 200 && !text.includes("<") ? text : "");
    }
    return { text: api.hideText(message.trim()) || `${incoming.method} returned ${status}` };
  }

  /** The request that failed, without secrets. Undefined if it was too large. */
  function readIncoming({ incoming, body }) {
    if (!body.whole) return undefined;
    const headers = api.pairs(incoming.rawHeaders)
      .filter(([name]) => !/^(host|connection|content-length|transfer-encoding|keep-alive|expect)$|^(x-forwarded|cf-)/i.test(name))
      .map(([name, value]) => [name, api.isSecretName(name) ? api.HIDDEN : api.hideText(value)]);
    const url = api.hideUrl(new URL(incoming.url, "http://localhost")).slice("http://localhost".length);
    const { json, text, base64 } = api.pack({ status: 200, headers: [], body: body.bytes });
    const saved = { method: incoming.method, url, headers };
    if (base64 !== undefined) return { ...saved, body: base64, encoding: "base64" };
    return { ...saved, body: json !== undefined ? JSON.stringify(json) : (text ?? "") };
  }

  const counts = new Map();

  function save(scope, status, thrown, dying = false) {
    try {
      const { incoming } = scope;
      api.forget();
      if (incoming) api.rememberRequest({ headers: api.pairs(incoming.rawHeaders), body: scope.body.bytes });
      const requests = [];
      const missing = [];
      const all = [...catalog.values(), ...(scope === outside ? [] : early), ...scope.answers];
      for (const { result } of all) if (result) api.rememberRows(result);
      const whole = all.filter(({ request, answer }) => request && answer);
      // First learn every secret, then write.
      for (const { request, answer } of whole) {
        api.rememberRequest(request);
        if (answer.error) continue;
        api.rememberHeaders(answer.headers);
        try {
          api.rememberData(JSON.parse(answer.body.toString("utf8")));
        } catch {
          // Not JSON.
        }
      }
      for (const { name, request, answer, query, result, port } of all) {
        if (query) requests.push({ request: api.describeQuery(query), answer: api.packRows(query, result, port) });
        else if (request && answer) requests.push({ request: api.describe(request), answer: api.pack(answer) });
        else missing.push(api.hideText(name));
      }
      missing.push(...scope.missing);
      const { text, frame } = errorOf(scope, thrown ?? scope.error, status);
      const here = [pathToFileURL(process.cwd()).href + "/", process.cwd() + path.sep];
      const where = here.reduce((text, dir) => text?.replaceAll(dir, ""), frame?.replace(/^at /, ""))?.replaceAll("\\", "/");
      const send = incoming && readIncoming(scope);
      const route = incoming ? `${incoming.method} ${api.hideUrl(new URL(incoming.url, "http://localhost")).slice(16).split("?")[0]}` : "";
      // The same error at another order number is the same error.
      const same = [text, incoming?.method, status ?? "crash"].join("\n").replace(/\d+/g, "#");
      const id = createHash("sha256").update(same).digest("hex").slice(0, 10);
      const now = Date.now();
      const count = counts.get(id) ?? { total: 0, unsent: 0, written: 0 };
      if (!counts.has(id) && counts.size >= 1000) return;
      counts.set(id, count);
      count.total++;
      count.unsent++;
      const crash = {
        version: 1, id, time: new Date(now).toISOString(), count: count.total, error: { text, where }, route, status,
        command: command(), node: process.versions.node, send, requests, missing,
      };
      if (now - count.written > MINUTE) {
        count.written = now;
        write(crash);
      }
      if (key) report(crash, count, dying);
    } catch (error) {
      // Watching must never break the app.
      complain(error);
    } finally {
      api.forget();
    }
  }

  let complained = false;
  function complain(error) {
    if (complained) return;
    complained = true;
    process.stderr.write(`[repro] Could not save an error: ${error.message}\n`);
  }

  function write(crash) {
    fs.mkdirSync(folder, { recursive: true });
    const file = path.join(folder, `${crash.id}.json`);
    const old = fs.existsSync(file);
    if (!old && fs.readdirSync(folder).length >= MAX_FILES) return;
    // They hold customers' data, so they should not be committed by accident.
    if (!old) fs.writeFileSync(path.join(folder, ".gitignore"), "*\n");
    fs.writeFileSync(file, JSON.stringify(crash, null, 2) + "\n", { mode: 0o600 });
    if (!old) process.stderr.write(`[repro] Saved ${crash.error.text.split("\n")[0]}. Reproduce it with: npx @mantitup/repro crash . ${crash.id} --out <folder>\n`);
  }

  // ---- Repro Cloud ---------------------------------------------------------

  const waiting = new Map();
  let timer;
  let lastSent = 0;

  function report({ id, time, error, route, status, node, ...rest }, count, dying) {
    const last = Date.parse(time);
    const entry = { id, text: error.text, where: error.where, route, status, node, last, count: count.unsent };
    if (process.env.REPRO_SEND === "replay" && (!count.replayed || last - count.replayed > 60 * MINUTE)) {
      const replay = { version: 1, id, time, error, route, status, node, ...rest };
      if (JSON.stringify(replay).length <= MAX_BODY) entry.replay = replay;
    }
    waiting.set(id, { ...waiting.get(id), ...entry });
    if (dying) return sendNow(waiting.get(id));
    // The first error goes out at once, and the rest together once a minute.
    timer ??= setTimeout(send, Math.max(1000, lastSent + MINUTE - last)).unref();
  }

  function take(now) {
    // One replay in each message, so that none gets too large.
    const first = now ?? waiting.values().next().value;
    const errors = [first, ...[...waiting.values()].filter((entry) => entry !== first && !entry.replay)].slice(0, 20);
    for (const { id, replay } of errors) {
      waiting.delete(id);
      counts.get(id).unsent = 0;
      if (replay) counts.get(id).replayed = Date.now();
    }
    return JSON.stringify({ errors });
  }

  const allowed = /^https:\/\/|^http:\/\/(localhost|127\.0\.0\.1)(:|\/|$)/.test(cloud);
  const headers = { authorization: `Bearer ${key}`, "content-type": "application/json" };

  async function send() {
    timer = undefined;
    lastSent = Date.now();
    if (!allowed || !realFetch) return;
    try {
      const { status } = await during.exit(() =>
        realFetch(`${cloud}/api/d/errors`, { method: "POST", headers, body: take(), signal: AbortSignal.timeout(10_000) }));
      if (status === 401) complain(new Error("Repro Cloud does not accept REPRO_KEY"));
    } catch {
      // Without a connection the files are still there.
    }
    if (waiting.size) timer = setTimeout(send, MINUTE).unref();
  }

  /** The app is about to end, so this waits, but not for long. */
  function sendNow(entry) {
    if (!allowed) return;
    const script = `fetch(process.env.REPRO_TO,{method:"POST",headers:JSON.parse(process.env.REPRO_HEADERS),body:require("fs").readFileSync(0)}).catch(()=>{})`;
    require("node:child_process").spawnSync(process.execPath, ["-e", script], {
      input: take(entry), timeout: 3000, stdio: ["pipe", "ignore", "ignore"], windowsHide: true,
      env: { ...process.env, NODE_OPTIONS: "", REPRO_TO: `${cloud}/api/d/errors`, REPRO_HEADERS: JSON.stringify(headers) },
    });
  }
}
