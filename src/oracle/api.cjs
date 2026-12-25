// Written by Repro (https://repro.mantitup.tech).
//
// Gives a program the API answers recorded in repro-api.json, so that a bug
// shows without a network and the same way every time.
//
//   node repro-api.cjs
//
// This runs the command in repro-api.json and lists the answers it got.
//
// It covers `fetch`, `node:http` and `node:https`, and everything built on
// them. Any other connection to another computer is refused. While recording,
// passwords, tokens and cookies are replaced before anything is saved.
"use strict";

const { createHash } = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const zlib = require("node:zlib");

const RECORDING = path.join(__dirname, "repro-api.json");
const HIDDEN = "REDACTED";

/** npm and npx run on Node.js too, and their own requests are not the program's. */
function isPackageManager() {
  return /^(npm|npx|pnpm|pnpx|yarn|corepack)(-cli)?(\.c?js)?$/.test(path.basename(process.argv[1] ?? ""));
}

function launch() {
  const { command } = JSON.parse(fs.readFileSync(RECORDING, "utf8"));
  const load = `--require "${__filename.replaceAll("\\", "/")}"`;
  const child = require("node:child_process").spawn(command, {
    cwd: __dirname,
    env: { ...process.env, REPRO_API_SHOW: "1", NODE_OPTIONS: `${process.env.NODE_OPTIONS ?? ""} ${load}`.trim() },
    shell: true,
    stdio: "inherit",
  });
  child.on("exit", (code) => {
    process.exitCode = code ?? 1;
  });
}

// ---- Secrets -----------------------------------------------------------

/** Secret values seen so far. They are replaced wherever they turn up. */
const secrets = new Set();
const SECRET_NAME =
  /^(auth|authorization|proxyauthorization|cookie|setcookie|pwd|passwd|passcode|pin|otp|cvv|cvc|cardnumber|ssn|jwt|sid|session|sessionid|signature|credentials?)$|(password|passphrase|secret|secretkey|token|apikey|accesskey|privatekey)$/;
const SECRET_VARIABLE = /(KEY|TOKEN|SECRET|PASSWORD|PASSWD|PASS|PWD|CREDENTIALS?)$/i;
const SECRET_TEXT = [
  /\beyJ[\w-]+\.[\w-]+\.[\w-]*/g,
  /\b[spr]k_(live|test)_\w+/g,
  /\bsk-[\w-]{20,}/g,
  /\bgh[pousr]_\w{20,}/g,
  /\bgithub_pat_\w+/g,
  /\bA(KI|SI)A[0-9A-Z]{16}\b/g,
  /\bAIza[\w-]{30,}/g,
  /\bxox[abeoprs]-[\w-]+/g,
  /\bBearer\s+[\w.~+/=-]{8,}/gi,
  /-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----/g,
];
const isSecretName = (name) => SECRET_NAME.test(name.toLowerCase().replace(/[^a-z0-9]/g, ""));

/** Start again for another request. */
const forget = () => secrets.clear();

function remember(value) {
  // Shorter ones, such as `true` or a PIN, also appear in harmless text.
  if (typeof value === "string" && value.length >= 8 && value !== HIDDEN) secrets.add(value);
}

/** Collect the secrets a request can hold, and those of the environment, which a `.env` file adds to. */
function rememberRequest({ headers, body }) {
  for (const [name, value] of Object.entries(process.env)) {
    if (SECRET_VARIABLE.test(name)) remember(value);
  }
  rememberHeaders(headers);
  rememberData(parseJson(body.toString("utf8")));
}

function hideText(text) {
  for (const secret of [...secrets].sort((a, b) => b.length - a.length)) {
    text = text.replaceAll(secret, HIDDEN).replaceAll(encodeURIComponent(secret), HIDDEN);
  }
  for (const pattern of SECRET_TEXT) text = text.replace(pattern, HIDDEN);
  return text;
}

/** The same data, with secrets replaced. Empty values are kept: they may be the bug. */
function hideData(data, name = "") {
  if (Array.isArray(data)) return data.map((item) => hideData(item, name));
  if (data && typeof data === "object") {
    return Object.fromEntries(Object.entries(data).map(([key, value]) => [key, hideData(value, key)]));
  }
  if (isSecretName(name) && data !== null && data !== "" && typeof data !== "boolean") return HIDDEN;
  return typeof data === "string" ? hideText(data) : data;
}

function rememberData(data, name = "") {
  if (data && typeof data === "object") {
    for (const [key, value] of Object.entries(data)) rememberData(value, Array.isArray(data) ? name : key);
  } else if (isSecretName(name)) {
    remember(data);
  }
}

function hideUrl(address) {
  const url = new URL(address);
  url.username = url.password = url.hash = "";
  for (const [name, value] of [...url.searchParams]) {
    if (isSecretName(name) && value) url.searchParams.set(name, HIDDEN);
  }
  return hideText(url.href);
}

function rememberHeaders(headers) {
  for (const [name, value] of headers) {
    if (!isSecretName(name)) continue;
    // `Bearer abc`, `Basic abc` and `a=1; b=2` hold the secret in parts.
    for (const part of value.split(/[\s;,]+/)) {
      remember(part);
      if (/cookie/i.test(name)) remember(part.slice(part.indexOf("=") + 1));
    }
  }
}

function parseJson(text) {
  try {
    const data = JSON.parse(text);
    return data && typeof data === "object" ? data : undefined;
  } catch {
    return undefined;
  }
}

// ---- Which recorded answer belongs to a request ------------------------

/** Headers that Node.js and libraries add by themselves. */
const AUTOMATIC = new Set([
  "accept", "accept-encoding", "accept-language", "connection", "content-length", "date", "host",
  "keep-alive", "sec-fetch-mode", "traceparent", "tracestate", "transfer-encoding", "user-agent",
]);

/**
 * What makes two requests the same: method, address, body and the names of
 * the headers. Header values can be secret or change on every run.
 */
function describe({ method, url, headers, body }) {
  let text = body.toString("latin1");
  const type = headers.find(([name]) => name.toLowerCase() === "content-type")?.[1] ?? "";
  // Forms with files are separated by a random word.
  const boundary = /boundary="?([^";]+)/.exec(type)?.[1];
  if (boundary) text = text.replaceAll(boundary, "boundary");
  const data = parseJson(body.toString("utf8"));
  if (data) text = JSON.stringify(hideData(data));
  else if (type.includes("x-www-form-urlencoded")) text = hideUrl("form:?" + text);
  else text = hideText(text);
  const names = headers.map(([name]) => name.toLowerCase()).filter((name) => !AUTOMATIC.has(name));
  return {
    method,
    url: hideUrl(url),
    headers: [...new Set(names)].sort(),
    body: body.length ? createHash("sha256").update(text).digest("hex").slice(0, 16) : "",
  };
}

// ---- Saving an answer --------------------------------------------------

/** They describe how the answer travelled, which is different now. */
const TRAVEL = new Set(["connection", "content-encoding", "content-length", "keep-alive", "transfer-encoding"]);

function pack(answer) {
  if (answer.error) return { error: { ...answer.error, message: hideText(answer.error.message) } };
  const { status, statusText, headers, body, url } = answer;
  const saved = { status };
  if (statusText) saved.statusText = statusText;
  // Where redirects led.
  if (url) saved.url = hideUrl(url);
  saved.headers = headers
    .filter(([name]) => !TRAVEL.has(name.toLowerCase()))
    .map(([name, value]) => [name, isSecretName(name) ? HIDDEN : hideText(value)]);
  const text = body.toString("utf8");
  if (!body.length) return saved;
  if (!Buffer.from(text, "utf8").equals(body)) return { ...saved, base64: body.toString("base64") };
  const data = parseJson(text);
  if (!data) return { ...saved, text: hideText(text) };
  const hidden = hideData(data);
  // As JSON it is easier to review. Keep the text if that would change it.
  const same = JSON.stringify(data) === text;
  const clean = JSON.stringify(hidden) === JSON.stringify(data);
  return same || !clean ? { ...saved, json: hidden } : { ...saved, text };
}

function unpack({ error, status, statusText = "", url, headers = [], json, text, base64 }) {
  if (error) return { error };
  const body = base64 !== undefined ? Buffer.from(base64, "base64")
    : Buffer.from(json !== undefined ? JSON.stringify(json) : (text ?? ""), "utf8");
  return { status, statusText, url, headers, body };
}

const describeError = (error) => ({
  name: error.name, message: error.message, code: error.code, syscall: error.syscall,
});

// ---- Errors a server handles by itself --------------------------------------

/** `TypeError: x is not a function (in total)`, from an error or the stack a framework prints. */
function describeThrown(error) {
  const text = error instanceof Error || typeof error?.stack === "string" ? String(error.stack) : String(error);
  const lines = text.split("\n");
  const frame = lines.findIndex((line) => /^\s+at /.test(line));
  const message = (frame > 0 ? lines.slice(0, frame).join("\n") : lines[0]).trim();
  const own = lines.slice(Math.max(frame, 0)).find((line) => /^\s+at /.test(line) && !/node_modules|\(?node:/.test(line));
  const [, name] = /^\s+at (?:async )?(?:new )?(\S+)(?: \[as \w+\])? \(/.exec(own ?? "") ?? [];
  return { text: hideText(message.slice(0, 2000)) + (name ? ` (in ${name})` : ""), frame: own?.trim() };
}

/** Call `note` with each error the program prints, or gives to the crash catcher. */
function noteErrors(note) {
  const looksLikeError = (value) =>
    value instanceof Error || (typeof value === "string" && /^[\w$. ]*(Error|Exception)\b/.test(value) && /\n\s+at /.test(value));
  const { error: print } = console;
  console.error = function (...args) {
    const found = args.find(looksLikeError);
    if (found) note(describeThrown(found).text, found);
    return print.apply(this, args);
  };
  globalThis[Symbol.for("repro.report")] = (error) => note(describeThrown(error).text, error);
}

// ---- Reading requests ------------------------------------------------------

const isLocal = (host) => !host || /^(localhost|127\.\d+\.\d+\.\d+|::1|\[::1\]|0\.0\.0\.0|::)$/i.test(host);

const pairs = (raw) => raw.flatMap((name, i) => (i % 2 ? [] : [[name, raw[i + 1]]]));

const DECODERS = {
  gzip: zlib.gunzipSync, "x-gzip": zlib.gunzipSync, deflate: zlib.inflateSync, br: zlib.brotliDecompressSync,
  zstd: zlib.zstdDecompressSync,
};

function readOptions(protocol, args) {
  const url = typeof args[0] === "string" || args[0] instanceof URL ? new URL(args.shift()) : null;
  const given = args[0] && typeof args[0] === "object" ? args.shift() : {};
  const callback = args.find((arg) => typeof arg === "function");
  const fromUrl = url && {
    protocol: url.protocol, hostname: url.hostname.replace(/^\[|\]$/g, ""), port: url.port || undefined,
    path: url.pathname + url.search,
    ...(url.username && { auth: `${decodeURIComponent(url.username)}:${decodeURIComponent(url.password)}` }),
  };
  const options = { ...fromUrl, ...given };
  options.protocol ??= given.agent?.protocol ?? protocol;
  const host = options.hostname || options.host || "localhost";
  const port = options.port || options.defaultPort || (options.protocol === "https:" ? 443 : 80);
  const address = new URL(`${options.protocol}//${host.includes(":") && !host.startsWith("[") ? `[${host}]` : host}`);
  address.port = port;
  return { options, callback, port, address: address.origin + (options.path || "/") };
}

function install() {
  const http = require("node:http");
  const https = require("node:https");
  const net = require("node:net");
  const { Duplex } = require("node:stream");

  const recording = process.env.REPRO_API_RECORD === "1";
  const logFile = process.env.REPRO_API_LOG;
  const show = process.env.REPRO_API_SHOW === "1";
  // The program may replace these later.
  const { appendFileSync } = fs;
  const { fetch: realFetch, Request, Response } = globalThis;
  const real = { "http:": http.request, "https:": https.request };

  function log(entry) {
    if (logFile) appendFileSync(logFile, JSON.stringify(entry) + "\n");
  }

  function print({ method, url }, { status, json, text, error, caught }) {
    if (!show) return;
    const body = json !== undefined ? JSON.stringify(json) : (text ?? "");
    const short = body.length > 200 ? `${body.slice(0, 200)}...` : body;
    process.stderr.write(`[repro] ${method} ${url} -> ${status ?? error?.message} ${short}`.trimEnd() + "\n");
    if (caught) process.stderr.write(`[repro] ${caught}\n`);
  }

  // ---- Answers from the recording ----------------------------------------

  const answers = new Map();
  /** The request that made a server fail, if this is a crash that was caught. */
  let send;
  if (!recording) {
    const saved = JSON.parse(fs.readFileSync(RECORDING, "utf8"));
    send = saved.send;
    saved.requests.forEach((entry, index) => {
      const key = JSON.stringify(entry.request);
      if (!answers.has(key)) answers.set(key, []);
      answers.get(key).push({ index, ...entry });
      // A running app often has another address for the same API.
      const anywhere = JSON.stringify(withoutHost(entry.request));
      if (saved.caught && !answers.has(anywhere)) answers.set(anywhere, answers.get(key));
    });
  }

  function withoutHost(request) {
    const { pathname, search } = new URL(request.url);
    return { ...request, url: pathname + search };
  }

  /** The answers to the same request come in order, and the last one repeats. */
  function recorded(request) {
    rememberRequest(request);
    const what = describe(request);
    const list = answers.get(JSON.stringify(what)) ?? answers.get(JSON.stringify(withoutHost(what)));
    const name = `${what.method} ${what.url}`;
    if (!list) {
      log({ missed: name });
      throw new Error(`Repro has no recorded answer for ${name}`);
    }
    const entry = list.length > 1 ? list.shift() : list[0];
    log({ index: entry.index });
    print(what, entry.answer);
    return unpack(entry.answer);
  }

  /** Ask the real API, save its answer without secrets, and return it unchanged. */
  async function record(request, ask) {
    const started = process.hrtime.bigint().toString();
    rememberRequest(request);
    const answer = await ask();
    if (!answer.error) {
      rememberHeaders(answer.headers);
      rememberData(parseJson(answer.body.toString("utf8")));
    }
    log({ started, request: describe(request), answer: pack(answer) });
    return answer;
  }

  // ---- Servers in this process -------------------------------------------

  /** Ports this program listens on. Requests to them run its own code, so they are not recorded. */
  const ownPorts = new Map();
  const { listen } = net.Server.prototype;
  net.Server.prototype.listen = function (...args) {
    if (send) args = onAnyPort(args);
    this.once("listening", () => {
      const port = this.address()?.port;
      if (!port) return;
      if (send && (this instanceof http.Server || this instanceof https.Server)) sendTo(this, port);
      ownPorts.set(port, this);
      this.once("close", () => ownPorts.delete(port));
    });
    return listen.apply(this, args);
  };

  const portOf = (url) => Number(url.port) || (url.protocol === "https:" ? 443 : 80);

  /** Several copies of the server run at once, so none may insist on its port. */
  function onAnyPort([first, ...rest]) {
    if (first && typeof first === "object" && first.port !== undefined) return [{ ...first, port: 0 }, ...rest];
    return typeof first === "number" || /^\d+$/.test(first) ? [0, ...rest] : [first, ...rest];
  }

  let caught;
  /** Send the saved request to the server once it listens, note its answer and end. */
  function sendTo(server, port) {
    const { method, url, headers, body = "", encoding = "utf8" } = send;
    send = undefined;
    const protocol = server instanceof https.Server ? "https:" : "http:";
    noteErrors((text) => {
      caught ??= text;
    });
    const outgoing = real[protocol].call(protocol === "https:" ? https : http, {
      protocol, port, method, path: url, host: "localhost", agent: false, rejectUnauthorized: false,
    });
    for (const [name, value] of grouped(headers)) outgoing.setHeader(name, value);
    outgoing.on("response", (incoming) => {
      const chunks = [];
      incoming.on("data", (chunk) => chunks.push(chunk));
      incoming.on("end", () => {
        // Express prints an error just after the answer.
        setTimeout(() => {
          logOwn(method, `http://localhost${url}`, incoming.statusCode, Buffer.concat(chunks));
          process.exit();
        }, 20);
      });
    });
    // The server crashed or hung up. Its own error says more.
    outgoing.on("error", () => {});
    outgoing.end(Buffer.from(body, encoding));
  }

  /**
   * Whether the program asks its own server. That server then only has to run
   * while something waits for it, so a program that never stops it ends too.
   */
  function isOwn(url) {
    const server = isLocal(url.hostname) && ownPorts.get(portOf(url));
    if (server && !server.reproUnref) {
      server.reproUnref = true;
      server.unref();
      server.on("connection", (socket) => socket.unref());
    }
    return Boolean(server);
  }

  const watching = Boolean(logFile) || show;

  function logOwn(method, address, status, body) {
    const url = new URL(address);
    // The port is often random.
    url.host = "localhost";
    url.port = "";
    const text = body.toString("utf8");
    const data = parseJson(text);
    const answer = data ? { status, json: hideData(data) } : { status, text: hideText(text.slice(0, 2000)) };
    if (caught) answer.caught = caught;
    const request = { method, url: hideUrl(url.href) };
    log({ own: { request, answer } });
    print(request, answer);
  }

  // ---- fetch -------------------------------------------------------------

  /** The program stopped waiting before the API answered. */
  const NO_ANSWER = { name: "aborted", message: "no answer in time" };

  /** Wait as long as the program did. An open connection would keep Node.js running too. */
  async function untilGivenUp(listen) {
    const running = setInterval(() => {}, 60_000);
    await new Promise(listen);
    clearInterval(running);
  }

  const NO_BODY = new Set([101, 103, 204, 205, 304]);

  async function answerFetch(request, signal, options, where) {
    const url = new URL(request.url);
    if (isOwn(url)) {
      const { method } = request;
      const response = await realFetch(request, options);
      // Read a copy, so that the program can still read the answer. A stream of events may never end.
      const endless = response.headers.get("content-type")?.startsWith("text/event-stream");
      if (watching && !endless) logOwn(method, url.href, response.status, Buffer.from(await response.clone().arrayBuffer()));
      return response;
    }
    const { method, redirect } = request;
    const headers = [...request.headers];
    const body = Buffer.from(await request.arrayBuffer());
    const asked = { method, url: request.url, headers, body };
    let answer;
    if (recording) {
      answer = await record(asked, async () => {
        try {
          const response = await realFetch(request.url, {
            ...options, method, headers, redirect, signal, body: body.length ? body : undefined,
          });
          return {
            status: response.status, statusText: response.statusText, headers: [...response.headers],
            body: Buffer.from(await response.arrayBuffer()), url: response.redirected ? response.url : undefined,
          };
        } catch (error) {
          if (signal.aborted) return { error: NO_ANSWER, thrown: error };
          return { error: describeError(error.cause ?? error), thrown: error };
        }
      });
      if (answer.thrown) throw answer.thrown;
    } else {
      signal.throwIfAborted();
      answer = recorded(asked);
      if (answer.error?.name === NO_ANSWER.name) {
        await untilGivenUp((done) => (signal.aborted ? done() : signal.addEventListener("abort", done)));
        signal.throwIfAborted();
      }
      if (answer.error) {
        const error = new TypeError("fetch failed", { cause: networkError(answer.error) });
        error.stack = `TypeError: fetch failed\n${where}`;
        throw error;
      }
    }
    const response = new Response(NO_BODY.has(answer.status) ? null : answer.body, {
      status: answer.status, statusText: answer.statusText, headers: answer.headers,
    });
    Object.defineProperty(response, "url", { value: answer.url ?? request.url });
    return response;
  }

  function networkError({ name, message, code, syscall }) {
    const error = Object.assign(new Error(message), { ...(code && { code }), ...(syscall && { syscall }) });
    // Where Repro made it says nothing about the program.
    error.stack = `${name}: ${message}`;
    return error;
  }

  function fetch(input, options) {
    let request;
    try {
      request = new Request(input, options);
    } catch {
      return realFetch(input, options);
    }
    if (!/^https?:/.test(request.url)) return realFetch(input, options);
    // The caller's place, for errors that show up later.
    const here = {};
    Error.captureStackTrace(here, fetch);
    const extra = options?.dispatcher ? { dispatcher: options.dispatcher } : undefined;
    // The signal of `request` only follows this one while `request` is in use.
    const signal = options?.signal ?? (input instanceof Request ? input.signal : request.signal);
    return answerFetch(request, signal, extra, here.stack.split("\n").slice(1).join("\n"));
  }
  if (realFetch) globalThis.fetch = fetch;

  // ---- node:http and node:https ------------------------------------------

  /** One end of a connection that never leaves this process. */
  class End extends Duplex {
    waiting = null;
    _read() {
      const next = this.waiting;
      this.waiting = null;
      next?.();
    }
    _write(chunk, _encoding, next) {
      this.timer?.refresh();
      this.other.timer?.refresh();
      if (this.other.destroyed) return next();
      this.other.waiting = next;
      if (this.other.push(chunk)) this.other._read();
    }
    _final(next) {
      if (!this.other.destroyed) this.other.push(null);
      next();
    }
    _destroy(error, next) {
      clearTimeout(this.timer);
      this._read();
      if (this.other && !this.other.destroyed) this.other.destroy();
      next(error);
    }
    setTimeout(delay, callback) {
      clearTimeout(this.timer);
      this.timer = undefined;
      if (delay > 0) {
        if (callback) this.once("timeout", callback);
        this.timer = setTimeout(() => this.emit("timeout"), delay).unref();
      }
      return this;
    }
    setNoDelay() { return this; }
    setKeepAlive() { return this; }
    ref() { return this; }
    unref() { return this; }
  }

  /** Send the request for real, with the program's own options. */
  function ask(protocol, options, request) {
    return new Promise((resolve) => {
      const outgoing = real[protocol].call(protocol === "https:" ? https : http, {
        ...options, headers: undefined, setHost: false,
      });
      for (const [name, value] of grouped(request.headers)) outgoing.setHeader(name, value);
      outgoing.on("error", (error) => resolve({ error: describeError(error), thrown: error }));
      outgoing.on("response", (incoming) => {
        const chunks = [];
        incoming.on("data", (chunk) => chunks.push(chunk));
        incoming.on("error", (error) => resolve({ error: describeError(error), thrown: error }));
        incoming.on("end", () => {
          const headers = pairs(incoming.rawHeaders);
          let body = Buffer.concat(chunks);
          const decode = DECODERS[incoming.headers["content-encoding"]];
          if (decode && body.length) body = decode(body);
          resolve({ status: incoming.statusCode, statusText: incoming.statusMessage, headers, body });
        });
      });
      outgoing.end(request.body);
    });
  }

  /** Headers such as `Set-Cookie` can come more than once. */
  function grouped(headers) {
    const all = new Map();
    for (const [name, value] of headers) {
      const key = name.toLowerCase();
      if (all.has(key)) all.get(key)[1].push(value);
      else all.set(key, [name, [value]]);
    }
    return [...all.values()].map(([name, values]) => [name, values.length > 1 ? values : values[0]]);
  }

  const inside = http.createServer((incoming, outgoing) => {
    const { protocol, url, options, client } = incoming.socket.call;
    const chunks = [];
    incoming.on("data", (chunk) => chunks.push(chunk));
    const closed = new Promise((resolve) => client.once("close", resolve));
    incoming.on("end", async () => {
      const request = { method: incoming.method, url, headers: pairs(incoming.rawHeaders), body: Buffer.concat(chunks) };
      try {
        const answer = recording ? await record(request, () => {
          return Promise.race([ask(protocol, options, request), closed.then(() => ({ error: NO_ANSWER }))]);
        }) : recorded(request);
        if (answer.error?.name === NO_ANSWER.name) return await untilGivenUp((done) => closed.then(done));
        if (answer.error) return client.destroy(answer.thrown ?? networkError(answer.error));
        outgoing.statusMessage = answer.statusText;
        const headers = answer.headers.filter(([name]) => !TRAVEL.has(name.toLowerCase()));
        for (const [name, value] of grouped(headers)) outgoing.setHeader(name, value);
        outgoing.sendDate = false;
        outgoing.writeHead(answer.status);
        outgoing.end(answer.body);
      } catch (error) {
        client.destroy(error);
      }
    });
  });

  function patch(module, protocol) {
    const request = module.request;
    module.request = function (...args) {
      let call;
      try {
        call = readOptions(protocol, [...args]);
      } catch {
        return request.apply(this, args);
      }
      const { options, callback, port, address } = call;
      const url = new URL(address);
      const upgrade = Object.keys(options.headers ?? {}).some((name) => name.toLowerCase() === "upgrade");
      if (options.socketPath || upgrade || options.method === "CONNECT" || isOwn(url)) {
        const outgoing = request.apply(this, args);
        if (watching && isOwn(url) && !upgrade) watch(outgoing, address);
        return outgoing;
      }
      const client = new End();
      const server = new End();
      client.other = server;
      server.other = client;
      if (options.timeout) client.setTimeout(options.timeout);
      server.call = { protocol: options.protocol, url: address, options, client };
      const outgoing = real["http:"].call(http, {
        ...options, protocol: "http:", port, defaultPort: options.protocol === "https:" ? 443 : 80,
        agent: undefined, createConnection: () => client,
      }, callback);
      inside.emit("connection", server);
      return outgoing;
    };
    module.get = function (...args) {
      const outgoing = module.request(...args);
      outgoing.end();
      return outgoing;
    };
  }

  /** Note the answer of the program's own server without reading ahead of the program. */
  function watch(outgoing, address) {
    outgoing.prependOnceListener("response", (incoming) => {
      const chunks = [];
      const push = incoming.push;
      incoming.push = function (chunk, ...rest) {
        if (chunk) chunks.push(Buffer.from(chunk));
        else logOwn(outgoing.method, address, incoming.statusCode, Buffer.concat(chunks));
        return push.call(this, chunk, ...rest);
      };
    });
  }

  patch(http, "http:");
  patch(https, "https:");

  // ---- Everything else ---------------------------------------------------

  if (!recording) {
    const { connect } = net.Socket.prototype;
    net.Socket.prototype.connect = function (...args) {
      const first = Array.isArray(args[0]) ? args[0][0] : args[0];
      const { host, port, path: pipe } = first && typeof first === "object" ? first : { port: first, host: args[1] };
      if (pipe || typeof host !== "string" || isLocal(host)) return connect.apply(this, args);
      log({ missed: `a connection to ${host}:${port}` });
      process.nextTick(() => this.destroy(new Error(`Repro has no recording of the connection to ${host}:${port}`)));
      return this;
    };
  }

  // `import { request } from "node:http"` reads a copy made earlier.
  require("node:module").syncBuiltinESMExports();
}

if (require.main === module) launch();
// The crash catcher (npm/repro/catch.cjs) only uses the functions.
else if (globalThis[Symbol.for("repro.catch")]) {
  module.exports = {
    DECODERS, describe, describeError, describeThrown, forget, hideText, hideUrl, isLocal, isSecretName, noteErrors, pack, pairs, readOptions,
    rememberData, rememberHeaders, rememberRequest, HIDDEN,
  };
} else if (!isPackageManager()) install();
