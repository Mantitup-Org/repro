// One JSON-RPC message per line. The client can never supply a shell command,
// project path, install flag, or export destination.
import { createInterface } from "node:readline";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmdirSync } from "node:fs";
import { dirname, join } from "node:path";

const [, binary, root, version] = process.argv;
const protocols = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const tools = [
  {
    name: "repro_scan",
    description: "Run the trusted project's detected compiler, tests and build. List numbered failures.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
  },
  {
    name: "repro_reduce",
    description: "Reduce a numbered failure from the last successful repro_scan. Stops if the selection changes. Writes a new sibling folder.",
    inputSchema: {
      type: "object", required: ["pick"], additionalProperties: false,
      properties: { pick: { type: "integer", minimum: 1 } },
    },
  },
];
const send = (message) => process.stdout.write(JSON.stringify({ jsonrpc: "2.0", ...message }) + "\n");
const error = (id, code, message) => send({ id, error: { code, message } });
const text = (id, value, isError) => send({ id, result: { content: [{ type: "text", text: value }], isError } });

let identities = [];
function call(id, params) {
  const { name, arguments: args = {} } = params;
  const reduce = name === "repro_reduce";
  if (!reduce && name !== "repro_scan") return error(id, -32602, "Unknown tool");
  if (!args || typeof args !== "object" || Array.isArray(args) ||
      Object.keys(args).length !== (reduce ? 1 : 0) ||
      (reduce && (!Number.isSafeInteger(args.pick) || args.pick < 1))) {
    return error(id, -32602, "Invalid tool arguments");
  }
  const argv = ["scan", root];
  const selected = reduce ? identities[args.pick - 1] : undefined;
  if (reduce && !selected) return text(id, "Run repro_scan first and choose a listed failure.", true);
  if (!reduce) identities = [];
  let out;
  if (reduce) {
    out = mkdtempSync(join(dirname(root), "repro-export-"));
    argv.push("--pick", String(args.pick), "--out", out);
  }
  const run = spawnSync(binary, argv, {
    input: reduce ? JSON.stringify(selected) + "\n" : "",
    encoding: "utf8", stdio: "pipe", windowsHide: true,
    maxBuffer: 8 * 1024 * 1024, env: { ...process.env, NO_COLOR: "1", REPRO_MCP_SCAN: "1" },
  });
  if (out && !run.stdout?.trim()) {
    try { rmdirSync(out); } catch { /* Keep partial exports for review. */ }
  }
  const failed = !!run.error || run.status !== 0 || (reduce && !run.stdout?.trim());
  if (failed) identities = [];
  else if (!reduce) identities = JSON.parse(run.stdout);
  const result = [run.error?.message, run.stderr, reduce && run.stdout].filter(Boolean).join("\n").trim();
  text(id, result || "No output", failed);
}

let initialized = false;
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  let request;
  try { request = JSON.parse(line); }
  catch { error(null, -32700, "Parse error"); continue; }
  if (request?.jsonrpc !== "2.0" || typeof request.method !== "string") {
    error(null, -32600, "Invalid request");
    continue;
  }
  const { method, id, params = {} } = request;
  if (id === undefined) continue;
  if (typeof id !== "string" && !Number.isSafeInteger(id)) {
    error(null, -32600, "Invalid id");
    continue;
  }
  if (!params || typeof params !== "object" || Array.isArray(params)) {
    error(id, -32602, "Invalid parameters");
    continue;
  }
  if (method === "initialize") {
    const protocolVersion = protocols.includes(params.protocolVersion) ? params.protocolVersion : protocols[0];
    send({ id, result: { protocolVersion, capabilities: { tools: {} }, serverInfo: { name: "repro", version } } });
    initialized = true;
  } else if (method === "ping") send({ id, result: {} });
  else if (!initialized) error(id, -32002, "Initialize first");
  else if (method === "tools/list") send({ id, result: { tools } });
  else if (method === "tools/call") {
    try { call(id, params); } catch (err) { text(id, err.message, true); }
  } else error(id, -32601, "Method not found");
}
