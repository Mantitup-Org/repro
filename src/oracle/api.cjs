// Written by Repro (https://repro.mantitup.tech).
//
// Gives a program the API answers recorded in repro-api.json, so that a bug
// shows without a network and the same way every time.
//
//   node repro-api.cjs
//
// This runs the command in repro-api.json and lists the answers it got.
//
// It covers `fetch`, `node:http`, `node:https` and PostgreSQL, and everything
// built on them. Any other connection to another computer is refused. While
// recording, passwords, tokens and cookies are replaced before anything is saved.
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
  // As in a script of package.json. On Windows the name can be `Path`.
  const paths = Object.keys(process.env).find((name) => name.toUpperCase() === "PATH") ?? "PATH";
  const programs = [path.join(__dirname, "node_modules", ".bin"), process.env[paths]].filter(Boolean).join(path.delimiter);
  const child = require("node:child_process").spawn(command, {
    cwd: __dirname,
    env: { ...process.env, [paths]: programs, REPRO_API_SHOW: "1", NODE_OPTIONS: `${process.env.NODE_OPTIONS ?? ""} ${load}`.trim() },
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
  /^(auth|authorization|proxyauthorization|cookie|setcookie|pwd|passwd|passcode|pin|otp|cvv|cvc|cardnumber|ssn|jwt|sid|session|sessionid|signature|credentials?)$|(password|passphrase|secret|secretkey|token|apikey|accesskey|privatekey)(hash|digest|salt)?$/;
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

// ---- PostgreSQL ------------------------------------------------------------
//
// This reads the messages between a program and its database, so it works with
// every library that speaks PostgreSQL's protocol from Node.js.

/** These hold no data, so any database gives the same answer. */
const CONTROL = /^\s*(begin|start transaction|commit|end|rollback|abort|savepoint|release|set|discard|deallocate|close|unlisten)\b/i;
const isControl = (sql) => sql.split(";").every((part) => !part.trim() || CONTROL.test(part));
const NO_BYTES = Buffer.alloc(0);
/** While recording, as much as a whole recording may hold. */
const MAX_ROWS = 4 * 1024 * 1024;

/** Whether this is the first thing a program says to a database, or asks for encryption before that. */
function isGreeting(chunk) {
  if (!Buffer.isBuffer(chunk) || chunk.length < 8 || chunk.readInt32BE(0) !== chunk.length) return undefined;
  const code = chunk.readInt32BE(4);
  if (code === 80877103) return "ssl";
  if (code === 80877104) return "gss";
  return code >>> 16 === 3 ? "start" : undefined;
}

/** Cuts a stream of bytes into messages. One longer than `max` comes without its body. */
function splitter(max, onMessage) {
  let rest = NO_BYTES;
  let skip = 0;
  let type;
  return (chunk) => {
    if (skip) {
      const cut = Math.min(skip, chunk.length);
      skip -= cut;
      if (skip) return;
      onMessage(type, null);
      chunk = chunk.subarray(cut);
    }
    let all = rest.length ? Buffer.concat([rest, chunk]) : chunk;
    while (all.length >= 5) {
      const end = all.readInt32BE(1) + 1;
      if (end < 5) throw new Error("Not a PostgreSQL message");
      type = String.fromCharCode(all[0]);
      if (end > all.length) {
        if (end <= max) break;
        skip = end - all.length;
        all = NO_BYTES;
        break;
      }
      onMessage(type, all.subarray(5, end));
      all = all.subarray(end);
    }
    rest = Buffer.from(all);
  };
}

/** Reads the parts of one message in order. */
class Parts {
  at = 0;
  constructor(bytes) {
    this.bytes = bytes;
  }
  text() {
    const end = this.bytes.indexOf(0, this.at);
    const text = this.bytes.toString("utf8", this.at, end);
    this.at = end + 1;
    return text;
  }
  short() {
    this.at += 2;
    return this.bytes.readInt16BE(this.at - 2);
  }
  long() {
    this.at += 4;
    return this.bytes.readInt32BE(this.at - 4);
  }
  list(read) {
    return Array.from({ length: this.short() }, read);
  }
  /** Bytes with their length in front, or null. */
  value() {
    const length = this.long();
    if (length < 0) return null;
    this.at += length;
    return Buffer.from(this.bytes.subarray(this.at - length, this.at));
  }
}

const formatOf = (formats, i) => (formats.length === 1 ? formats[0] : (formats[i] ?? 0));

/**
 * Follows one connection. `begin(sql)` is called when a query is sent, and
 * returns where to put it: `query` when it is known, `result` once it is there.
 */
function watchDatabase(max, begin) {
  const statements = new Map();
  const portals = new Map();
  /** What was sent and has no answer yet. */
  let queue = [];
  const start = (sql) => (isControl(sql) ? { sql, control: true } : { sql, entry: begin(sql) });

  const sent = splitter(max, (type, body) => {
    const parts = body && new Parts(body);
    if (type === "Q") {
      const sql = parts ? parts.text() : "a very long query";
      queue.push({ type, call: { ...start(sql), values: [] } });
    } else if (type === "P") {
      const name = parts ? parts.text() : "";
      const statement = { sql: parts ? parts.text() : "a very long query" };
      statement.call = start(statement.sql);
      statements.set(name, statement);
      queue.push({ type, call: statement.call });
    } else if (type === "B") {
      if (!parts) return void queue.push({ type });
      const portal = parts.text();
      const statement = statements.get(parts.text());
      if (!statement) return void queue.push({ type });
      const formats = parts.list(() => parts.short());
      const values = parts.list(() => parts.value()).map((bytes, i) => bytes && bytes.toString(formatOf(formats, i) ? "base64" : "utf8"));
      const call = statement.call ?? start(statement.sql);
      statement.call = undefined;
      Object.assign(call, { statement, values, formats: parts.list(() => parts.short()) });
      portals.set(portal, call);
      queue.push({ type, call });
    } else if (type === "D") {
      const isStatement = parts?.bytes[parts.at++] === 83;
      const name = parts?.text();
      const call = isStatement ? statements.get(name)?.call : portals.get(name);
      queue.push({ type, call, statement: isStatement ? statements.get(name) : call?.statement });
    } else if (type === "E") {
      const name = parts?.text();
      let call = portals.get(name);
      // A cursor asks for the next rows of the same query.
      if (call?.asked) portals.set(name, call = { ...call, ...start(call.sql), result: undefined });
      if (call) call.asked = true;
      queue.push({ type, call });
    } else if (type === "S" || type === "C") {
      queue.push({ type });
    }
  });

  function finish(call) {
    if (!call) return;
    // An error in one of these matters all the same.
    if (call.control && call.result?.error) call.entry = begin(call.sql);
    if (!call.entry || !call.result) return;
    if (call.large) return void call.entry.failed?.();
    const { sql, values = [], statement } = call;
    call.entry.query = { sql, values, types: statement?.types };
    call.entry.result = call.result;
    call.entry.finished?.();
  }

  const received = splitter(max, (type, body) => {
    const op = queue[0];
    const call = op?.call;
    if (type === "Z") {
      // After an error, the rest was ignored up to here.
      while (queue.length && queue[0].type !== "S" && queue[0].type !== "Q") queue.shift();
      const done = queue.shift();
      if (done?.type === "Q") finish(done.call);
    } else if (!op) {
      // It speaks by itself, such as a notice.
    } else if (type === "1" || type === "2" || type === "3") {
      queue.shift();
    } else if (type === "t") {
      if (op.statement && body) {
        const parts = new Parts(body);
        op.statement.types = parts.list(() => parts.long());
      }
    } else if (type === "T" || type === "n") {
      const parts = new Parts(type === "T" && body ? body : Buffer.alloc(2));
      const columns = parts.list(() => {
        const name = parts.text();
        parts.at += 6;
        const column = { name, type: parts.long() };
        parts.at += 6;
        return { ...column, format: parts.short() };
      });
      if (op.type === "D") {
        if (op.statement) op.statement.columns = columns;
        queue.shift();
      } else if (call) {
        (call.result ??= { sets: [] }).sets.push({ columns, rows: [] });
      }
    } else if (type === "D" && call) {
      const set = openSet(op);
      call.size = (call.size ?? 0) + (body?.length ?? max);
      if (call.size > max) call.large = true;
      if (call.large) set.rows = [];
      else {
        const parts = new Parts(body);
        set.rows.push(parts.list(() => parts.value()));
      }
    } else if ((type === "C" || type === "I" || type === "s") && call) {
      const set = openSet(op);
      set.tag = type === "C" ? new Parts(body).text() : type;
      if (op.type === "E") {
        queue.shift();
        finish(call);
      }
    } else if (type === "E") {
      const fields = {};
      const parts = new Parts(body ?? Buffer.alloc(1));
      while (parts.bytes[parts.at]) {
        const name = String.fromCharCode(parts.bytes[parts.at++]);
        fields[name] = parts.text();
      }
      if (call) {
        call.result = { sets: [], ...call.result, error: fields };
        if (op.type !== "Q") finish(call);
      }
      if (op.type !== "Q") while (queue.length && queue[0].type !== "S") queue.shift();
    } else if ((type === "G" || type === "H" || type === "W") && call) {
      // Copying files in or out is not saved.
      call.large = true;
    }
  });

  /** The rows that are coming in now. */
  function openSet({ type, call }) {
    const result = (call.result ??= { sets: [] });
    const last = result.sets.at(-1);
    if (last && last.tag === undefined) return last;
    const columns = type === "Q" ? [] : (call.statement?.columns ?? []);
    const set = { columns: columns.map((column, i) => ({ ...column, format: formatOf(call.formats ?? [], i) })), rows: [] };
    result.sets.push(set);
    return set;
  }

  return { sent, received };
}

const JSON_TYPES = new Set([114, 3802]);
const NUMBER_TYPES = new Set([20, 21, 23, 26, 700, 701, 1700]);
const TIME_TYPES = new Set([16, 1082, 1083, 1114, 1184, 1186, 1266]);
const TEXT_TYPES = new Set([18, 19, 25, 114, 1042, 1043]);
const LIST_TYPES = new Set([1009, 1014, 1015]);

/** The text of a value, or its bytes as base64 if the program asked for them in another form. */
function hideValue(bytes, { name, type, format }) {
  if (bytes === null) return null;
  if (isSecretName(name) && bytes.length && !TIME_TYPES.has(type)) {
    if (format && !TEXT_TYPES.has(type)) return { base64: Buffer.alloc(bytes.length).toString("base64") };
    if (NUMBER_TYPES.has(type)) return "0";
    return JSON_TYPES.has(type) ? `"${HIDDEN}"` : LIST_TYPES.has(type) ? `{${HIDDEN}}` : HIDDEN;
  }
  if (format && !TEXT_TYPES.has(type)) return { base64: bytes.toString("base64") };
  const text = bytes.toString("utf8");
  const data = JSON_TYPES.has(type) ? parseJson(text) : undefined;
  if (!data) return hideText(text);
  const hidden = JSON.stringify(hideData(data));
  return hidden === JSON.stringify(data) ? text : hidden;
}

/** Collect the secrets in the rows, which can come back in a later query. */
function rememberRows({ sets }) {
  for (const { columns, rows } of sets) {
    columns.forEach(({ name, type }, i) => {
      if (!JSON_TYPES.has(type) && !isSecretName(name)) return;
      for (const row of rows) {
        const text = row[i]?.toString("utf8");
        if (text) rememberData(JSON_TYPES.has(type) ? parseJson(text) : text, name);
      }
    });
  }
}

const tidy = (sql) => hideText(sql.replace(/\s+/g, " ").trim());
const fingerprint = (value) => value && createHash("sha256").update(hideText(value)).digest("hex").slice(0, 8);

/** What makes two queries the same. Its values can be private, so only their fingerprints are saved. */
const describeQuery = ({ sql, values }) => ({ sql: tidy(sql), values: values.map((value) => (value === null ? null : fingerprint(value) || "")) });

function packRows({ types }, { sets, error }, port) {
  const saved = {};
  if (port && port !== 5432) saved.port = port;
  if (types?.length) saved.types = types;
  if (sets.length) {
    saved.sets = sets.map(({ columns, rows, tag }) => ({
      columns: columns.map(({ name, type, format }) => (format ? [name, type, format] : [name, type])),
      rows: rows.map((row) => row.map((value, i) => hideValue(value, columns[i] ?? { name: "", type: 25 }))),
      tag,
    }));
  }
  if (error) saved.error = { message: hideText(error.M ?? ""), fields: Object.fromEntries(Object.entries(error).map(([k, v]) => [k, hideText(v)])) };
  return saved;
}

/** Follow every connection of this process to a database. See `watchDatabase` for `begin`. */
function watchConnections(max, begin) {
  const net = require("node:net");
  const { Socket } = net;
  const known = new WeakMap();
  const hear = (socket, chunk) => {
    try {
      known.get(socket)?.received(chunk);
    } catch {
      // Not what it looked like. The program goes on as before.
      known.set(socket, null);
    }
  };
  const { write } = Socket.prototype;
  Socket.prototype.write = function (chunk, encoding, ...rest) {
    const line = known.get(this);
    if (line) {
      try {
        line.sent(Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk, typeof encoding === "string" ? encoding : undefined));
      } catch {
        known.set(this, null);
      }
    } else if (line === undefined) {
      const greeting = isGreeting(chunk);
      // After asking for encryption, the greeting is still to come.
      if (greeting === "start") known.set(this, follow(this));
      else if (!greeting) known.set(this, null);
    }
    return write.call(this, chunk, encoding, ...rest);
  };

  function follow(socket) {
    const line = watchDatabase(max, (sql) => begin(sql, socket.remotePort));
    const { push } = socket;
    socket.push = function (chunk, ...rest) {
      if (chunk) hear(socket, chunk);
      return push.call(this, chunk, ...rest);
    };
    return line;
  }

  // Some libraries read into one buffer of their own instead, which never passes `push`.
  for (const [module, names] of [[net, ["connect", "createConnection"]], [require("node:tls"), ["connect"]]]) {
    for (const name of names) {
      const connect = module[name];
      module[name] = function (options, ...rest) {
        const callback = options?.onread?.callback;
        if (typeof callback !== "function") return connect.call(this, options, ...rest);
        const heard = function (size, buffer) {
          hear(socket, buffer.subarray(0, size));
          return callback.call(this, size, buffer);
        };
        const socket = connect.call(this, { ...options, onread: { ...options.onread, callback: heard } }, ...rest);
        return socket;
      };
    }
  }
}

// The other direction: a database that only knows the saved answers.

const cstring = (text) => Buffer.from(`${text}\0`, "utf8");
function int16(value) {
  const bytes = Buffer.alloc(2);
  bytes.writeInt16BE(value);
  return bytes;
}
function int32(value) {
  const bytes = Buffer.alloc(4);
  bytes.writeInt32BE(value);
  return bytes;
}
function message(type, ...parts) {
  const body = Buffer.concat(parts);
  return Buffer.concat([Buffer.from(type), int32(body.length + 4), body]);
}

const rowDescription = (columns, formats) => message("T", int16(columns.length), ...columns.flatMap(([name, type, format = 0], i) => [
  cstring(name), int32(0), int16(0), int32(type), int16(-1), int32(-1), int16(formats ? formatOf(formats, i) : format),
]));

function dataRow(row) {
  return message("D", int16(row.length), ...row.flatMap((value) => {
    if (value === null) return [int32(-1)];
    const bytes = typeof value === "string" ? Buffer.from(value, "utf8") : Buffer.from(value.base64, "base64");
    return [int32(bytes.length), bytes];
  }));
}

const errorMessage = (fields) => message("E", ...Object.entries(fields).flatMap(([name, text]) => [Buffer.from(name), cstring(text)]), Buffer.alloc(1));

/**
 * Speaks for the database on one connection. `peek(sql)` finds an answer to
 * describe, `take(sql, values)` the one for a query. They return undefined if
 * nothing was saved.
 */
function pretendDatabase(send, peek, take) {
  const statements = new Map();
  const portals = new Map();
  let state = "I";
  let ignoring = false;
  let begun = false;

  function fail(fields) {
    if (state === "T") state = "E";
    send(errorMessage({ S: "ERROR", V: "ERROR", ...fields }));
  }
  const unknown = (sql) => ({ C: "XX000", M: `Repro has no recorded answer for this query: ${sql}` });

  /** The answer to a statement that only controls the connection. */
  function control(sql) {
    const word = /^\s*(\w+)/.exec(sql)[1].toUpperCase();
    if (word === "BEGIN" || word === "START") state = "T";
    if (/^(COMMIT|END|ROLLBACK|ABORT)$/.test(word) && !/^\s*rollback\s+(work\s+|transaction\s+)?to\b/i.test(sql)) {
      const undone = state === "E";
      state = "I";
      return undone ? "ROLLBACK" : word === "END" ? "COMMIT" : word === "ABORT" ? "ROLLBACK" : word;
    }
    if (word === "ROLLBACK" && state === "E") state = "T";
    return word === "START" ? "START TRANSACTION" : word;
  }

  /** Returns false if the query failed. */
  function answer(sql, values, described) {
    const saved = take(sql, values);
    if (!saved && isControl(sql)) {
      // It can be several, such as `BEGIN; SET LOCAL ...`.
      for (const part of sql.split(";").filter((text) => text.trim())) send(message("C", cstring(control(part))));
      return true;
    }
    if (!saved) return fail(unknown(sql)), false;
    for (const { columns, rows, tag } of saved.sets ?? []) {
      if (!described && columns.length) send(rowDescription(columns));
      for (const row of rows) send(dataRow(row));
      if (tag === "I" || tag === "s") send(message(tag));
      else if (tag !== undefined) send(message("C", cstring(tag)));
    }
    if (saved.error) return fail(saved.error.fields), false;
    return true;
  }

  function read(type, body) {
    const parts = new Parts(body);
    if (type === "S") {
      ignoring = false;
      return send(message("Z", Buffer.from(state)));
    }
    if (ignoring) return;
    if (type === "Q") {
      answer(parts.text(), [], false);
      send(message("Z", Buffer.from(state)));
    } else if (type === "P") {
      statements.set(parts.text(), parts.text());
      send(message("1"));
    } else if (type === "B") {
      const portal = parts.text();
      const sql = statements.get(parts.text()) ?? "";
      const formats = parts.list(() => parts.short());
      const values = parts.list(() => parts.value()).map((bytes, i) => bytes && bytes.toString(formatOf(formats, i) ? "base64" : "utf8"));
      portals.set(portal, { sql, values, formats: parts.list(() => parts.short()) });
      send(message("2"));
    } else if (type === "D") {
      const isStatement = body[parts.at++] === 83;
      const name = parts.text();
      const portal = isStatement ? undefined : portals.get(name);
      const sql = portal ? portal.sql : (statements.get(name) ?? "");
      const saved = peek(sql, portal?.values);
      if (!saved && !isControl(sql)) {
        take(sql, portal?.values ?? []);
        ignoring = true;
        return fail(unknown(sql));
      }
      if (saved?.error && !saved.sets) {
        take(sql, portal?.values);
        ignoring = true;
        return fail(saved.error.fields);
      }
      if (isStatement) send(message("t", int16(saved?.types?.length ?? 0), ...(saved?.types ?? []).map(int32)));
      const columns = saved?.sets?.[0]?.columns ?? [];
      send(columns.length ? rowDescription(columns, portal?.formats ?? [0]) : message("n"));
    } else if (type === "E") {
      const { sql, values } = portals.get(parts.text()) ?? { sql: "", values: [] };
      if (!answer(sql, values, true)) ignoring = true;
    } else if (type === "C") {
      send(message("3"));
    }
  }

  const messages = splitter(Infinity, read);
  return (chunk) => {
    if (begun) return messages(chunk);
    const greeting = isGreeting(chunk);
    if (greeting === "ssl") return send(Buffer.from("S"));
    if (greeting === "gss") return send(Buffer.from("N"));
    if (!greeting) throw new Error("Repro only knows PostgreSQL here");
    begun = true;
    const settings = { server_version: "16.0", server_encoding: "UTF8", client_encoding: "UTF8", DateStyle: "ISO, MDY", integer_datetimes: "on", standard_conforming_strings: "on", TimeZone: "UTC" };
    send(Buffer.concat([
      message("R", int32(0)),
      ...Object.entries(settings).map(([name, value]) => message("S", cstring(name), cstring(value))),
      message("K", int32(1), int32(1)),
      message("Z", Buffer.from("I")),
    ]));
  };
}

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

  /** `app` is a server that keeps running, whose errors are noted too. */
  const recording = ["1", "app"].includes(process.env.REPRO_API_RECORD);
  const logFile = process.env.REPRO_API_LOG;
  const show = process.env.REPRO_API_SHOW === "1";
  // The program may replace these later.
  const { appendFileSync } = fs;
  const { fetch: realFetch, Request, Response } = globalThis;
  const real = { "http:": http.request, "https:": https.request };

  function log(entry) {
    if (logFile) appendFileSync(logFile, JSON.stringify(entry) + "\n");
  }

  function print({ method, url, sql }, { status, json, text, error, caught, sets }) {
    if (!show) return;
    if (sql) {
      const rows = (sets ?? []).reduce((sum, set) => sum + set.rows.length, 0);
      return void process.stderr.write(`[repro] ${sql.slice(0, 200)} -> ${error?.message ?? `${rows} ${rows === 1 ? "row" : "rows"}`}\n`);
    }
    const body = json !== undefined ? JSON.stringify(json) : (text ?? "");
    const short = body.length > 200 ? `${body.slice(0, 200)}...` : body;
    process.stderr.write(`[repro] ${method} ${url} -> ${status ?? error?.message} ${short}`.trimEnd() + "\n");
    if (caught) process.stderr.write(`[repro] ${caught}\n`);
  }

  if (process.env.REPRO_API_RECORD === "app") {
    noteErrors((caught) => log({ caught }));
    process.on("uncaughtExceptionMonitor", (error) => log({ crashed: describeThrown(error).text }));
  }

  // ---- Answers from the recording ----------------------------------------

  const answers = new Map();
  /** The same for queries to a database, by their text. */
  const queries = new Map();
  /** The database is replaced if there are answers from one, or a real one may be reached by accident. */
  let replaced = false;
  const databasePorts = new Set([5432, 5433, 6432, 6543]);
  /** The request that made a server fail, if this is a crash that was caught. */
  let send;
  /** Set if every answer is saved, so that nothing real on this computer may be reached either. */
  let alone = false;
  if (!recording) {
    const saved = JSON.parse(fs.readFileSync(RECORDING, "utf8"));
    send = saved.send;
    alone = saved.alone === true;
    replaced = Boolean(saved.caught) || saved.requests.some(({ request }) => request.sql);
    saved.requests.forEach((entry, index) => {
      if (entry.request.sql) {
        if (!queries.has(entry.request.sql)) queries.set(entry.request.sql, []);
        queries.get(entry.request.sql).push({ index, ...entry });
        if (entry.answer.port) databasePorts.add(entry.answer.port);
        return;
      }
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

  /**
   * The answer to a query. The same values come first. Others still count,
   * because times, random ids and removed tokens differ on every run.
   */
  function findQuery(sql, values) {
    const list = queries.get(tidy(sql)) ?? [];
    if (!values) return list.find(({ used }) => !used) ?? list.at(-1);
    const wanted = describeQuery({ sql, values }).values;
    const alike = list.filter(({ request }) =>
      request.values.length === wanted.length && request.values.every((value, i) => (value === null) === (wanted[i] === null)));
    const equal = alike.filter(({ request }) => request.values.every((value, i) => value === wanted[i]));
    return equal.find(({ used }) => !used) ?? equal.at(-1) ?? alike.find(({ used }) => !used) ?? alike.at(-1);
  }

  function takeQuery(sql, values) {
    const entry = findQuery(sql, values);
    if (entry) {
      entry.used = true;
      log({ index: entry.index });
      print(entry.request, entry.answer);
    } else if (!isControl(sql)) {
      log({ missed: `the database query ${tidy(sql)}` });
    }
    return entry?.answer;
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
      ownPorts.set(port, this);
      if (send && (this instanceof http.Server || this instanceof https.Server)) sendTo(this, port);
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

  /**
   * The request with the value of each `{{TOKEN}}`, which is only in the
   * environment. Without it, the app gets the name itself.
   */
  function filled({ url, headers, body = "", variables = [] }) {
    const fill = (text, change) => variables.reduce((filled, name) => {
      const value = process.env[name];
      return value === undefined ? filled : filled.replaceAll(`{{${name}}}`, () => change(value));
    }, text);
    const inJson = (value) => JSON.stringify(value).slice(1, -1);
    return {
      url: fill(url, (value) => value.replace(/[^!-~]+|["<>\\^`{|}]/g, encodeURIComponent)),
      headers: headers.map(([name, value]) => [name, fill(value, String)]),
      body: fill(body, parseJson(body) ? inJson : String),
    };
  }

  let caught;
  /** Send the saved request to the server once it listens, note its answer and end. */
  function sendTo(server, port) {
    const { method, url, encoding = "utf8" } = send;
    const { url: path, headers, body } = filled(send);
    send = undefined;
    const protocol = server instanceof https.Server ? "https:" : "http:";
    noteErrors((text) => {
      caught ??= text;
    });
    const outgoing = real[protocol].call(protocol === "https:" ? https : http, {
      protocol, port, method, path, host: "localhost", agent: false, rejectUnauthorized: false,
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
    const request = { method, url: hideUrl(url.href).replace(/%7B%7B(\w+)%7D%7D/g, "{{$1}}") };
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

  // ---- Databases ---------------------------------------------------------

  if (recording) {
    watchConnections(MAX_ROWS, (sql, port) => {
      const started = process.hrtime.bigint().toString();
      const entry = {};
      entry.finished = () => {
        rememberRequest({ headers: [], body: NO_BYTES });
        rememberRows(entry.result);
        log({ started, request: describeQuery(entry.query), answer: packRows(entry.query, entry.result, port) });
      };
      return entry;
    });
  }

  const pretended = new WeakSet();
  /** Let a socket believe it reached a database, without any connection. */
  function pretend(socket) {
    pretended.add(socket);
    const speak = pretendDatabase((bytes) => setImmediate(() => {
      if (!socket.destroyed) socket.push(bytes);
    }), (sql, values) => findQuery(sql, values)?.answer, takeQuery);
    socket.connecting = true;
    socket._read = () => {};
    socket._writev = null;
    socket._write = (chunk, encoding, next) => {
      try {
        speak(Buffer.from(chunk, encoding));
        next();
      } catch (error) {
        next(error);
      }
    };
    socket._final = (next) => {
      next();
      socket.push(null);
    };
    setImmediate(() => {
      if (socket.destroyed) return;
      socket.connecting = false;
      socket.emit("connect");
      socket.emit("ready");
      if (socket.encrypted) socket.emit("secureConnect");
    });
    return socket;
  }
  const isDatabase = (port, pipe) => (typeof pipe === "string" ? pipe.includes(".s.PGSQL.") : databasePorts.has(Number(port)));

  if (replaced) {
    // Nothing connects there. A program without an address would stop before it asks.
    if (queries.size) process.env.DATABASE_URL ??= "postgres://repro:repro@localhost:5432/repro";
    const tls = require("node:tls");
    const { connect } = tls;
    tls.connect = function (...args) {
      const options = args.find((arg) => arg && typeof arg === "object") ?? {};
      const port = typeof args[0] === "number" ? args[0] : options.port;
      if (options.socket ? !pretended.has(options.socket) : !isDatabase(port)) return connect.apply(this, args);
      const socket = Object.assign(new net.Socket(), { encrypted: true, authorized: true, getPeerCertificate: () => ({}) });
      const callback = args.find((arg) => typeof arg === "function");
      if (callback) socket.once("secureConnect", callback);
      return pretend(socket);
    };
  }

  // ---- Everything else ---------------------------------------------------

  if (!recording) {
    const { connect } = net.Socket.prototype;
    net.Socket.prototype.connect = function (...args) {
      const first = Array.isArray(args[0]) ? args[0][0] : args[0];
      const { host, port, path: pipe } = first && typeof first === "object" ? first
        : typeof first === "string" && !/^\d+$/.test(first) ? { path: first } : { port: first, host: args[1] };
      if (replaced && isDatabase(port, pipe) && !ownPorts.has(Number(port))) {
        const callback = (Array.isArray(args[0]) ? args[0] : args).find((arg) => typeof arg === "function");
        if (callback) this.once("connect", callback);
        return pretend(this);
      }
      const isHere = typeof host !== "string" || isLocal(host);
      if (pipe || (isHere && (!alone || ownPorts.has(Number(port))))) return connect.apply(this, args);
      log({ missed: `a connection to ${host ?? "localhost"}:${port}` });
      process.nextTick(() => this.destroy(new Error(`Repro has no recording of the connection to ${host ?? "localhost"}:${port}`)));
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
    DECODERS, describe, describeError, describeQuery, describeThrown, forget, hideText, hideUrl, isLocal, isSecretName, noteErrors, pack, packRows, pairs, pretendDatabase,
    readOptions, rememberData, rememberHeaders, rememberRequest, rememberRows, watchConnections, HIDDEN,
  };
} else if (!isPackageManager()) install();
