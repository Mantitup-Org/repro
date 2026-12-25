// A stand-in for PostgreSQL with one table, for tests/crash.rs. It prints its port.
// `node tests/database.cjs <api.cjs>`
"use strict";

globalThis[Symbol.for("repro.catch")] = true;
const { pretendDatabase } = require(require("node:path").resolve(process.argv[2]));

const customers = {
  1: ["1", "Ada", "ada@example.com", "hash-of-a-password", '{"theme":"dark","apiToken":"token-in-a-column"}'],
  2: ["2", "Bo", null, "another-hash-value", "{}"],
};
const columns = [["id", 23], ["name", 25], ["email", 25], ["password_hash", 25], ["prefs", 3802]];

function find(sql, values = []) {
  if (sql.startsWith("select 1")) return { sets: [{ columns: [["one", 23]], rows: [["1"]], tag: "SELECT 1" }] };
  if (sql.startsWith("insert")) return { error: { fields: { C: "23505", M: "duplicate key value" } } };
  if (!sql.startsWith("select")) return undefined;
  const rows = values.length ? [customers[values[0]]].filter(Boolean) : [];
  return { types: [23], sets: [{ columns, rows, tag: `SELECT ${rows.length}` }] };
}

const server = require("node:net").createServer((socket) => {
  const read = pretendDatabase((bytes) => socket.write(bytes), find, find);
  socket.on("error", () => {});
  socket.on("data", (chunk) => {
    // In pieces, as a network may deliver it.
    for (let at = 0; at < chunk.length; at += 1000) read(chunk.subarray(at, at + 1000));
  });
});
server.listen(0, "127.0.0.1", () => console.log(server.address().port));
