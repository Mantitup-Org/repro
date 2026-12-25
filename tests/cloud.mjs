import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { promisify } from "node:util";

const [, , binary, root] = process.argv;
const requests = [];
const server = createServer(async (req, res) => {
  let body = "";
  for await (const chunk of req) body += chunk;
  const auth = req.headers.authorization;
  requests.push([req.url, auth, JSON.parse(body)]);
  const replies = {
    "/api/d/me": { email: "test@example.invalid", plan: "pro" },
    "/api/d/share": { url: "https://example.invalid/r/test" },
    "/api/d/refresh": { access: "fresh", refresh: "rotated", expires_in: 3600 },
    "/api/d/revoke": {},
    "/api/d/start": { device_code: "code", user_code: "AAAA-BBBB", verification_url: "https://example.invalid/device",
      verification_url_complete: "https://example.invalid/device?code=AAAA-BBBB", interval: 2, expires_in: 60 },
    "/api/d/poll": { status: "ok", access: "new", refresh: "new-refresh", expires_in: 3600 },
  };
  if (auth === "Bearer unavailable") res.statusCode = 503;
  else if (req.url === "/api/d/revoke" && auth === "Bearer old") res.statusCode = 401;
  const only = req.url === "/api/d/share" && JSON.parse(body).only?.[0];
  if (only === "nobody") {
    res.statusCode = 422;
    replies[req.url] = { error: "unknown_users", users: ["nobody"] };
  } else if (only === "offline") res.statusCode = 503;
  res.end(JSON.stringify(replies[req.url] ?? {}));
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
try {
  const url = "http://127.0.0.1:" + server.address().port;
  const env = { ...process.env, APPDATA: root, XDG_CONFIG_HOME: root, HOME: root,
    REPRO_CLOUD_URL: url, NO_PROXY: "*", no_proxy: "*" };
  const run = (...args) => promisify(execFile)(binary, args, { env, timeout: 15000 });
  mkdirSync(join(root, "repro"));
  const saved = join(root, "repro", "credentials.json");
  writeFileSync(saved, JSON.stringify({ url, access: "old", refresh: "dummy", expires: 4102444800 }));
  const folder = join(root, "bug");
  mkdirSync(join(folder, "src"), { recursive: true });
  writeFileSync(join(folder, "README.md"), "# Reproduction of TS2322\n");
  writeFileSync(join(folder, "src", "main.ts"), "const n: number = 'x';");
  // A recording of API answers is part of the reproduction.
  writeFileSync(join(folder, "repro-api.cjs"), "// runs the command");
  writeFileSync(join(folder, "repro-api.json"), "{}");
  for (const name of [".dev.vars", ".dev.vars.local", ".NETRC", "secrets.json",
    "Service-Account.json", ".env", "id_ed25519", "a.keystore"]) {
    writeFileSync(join(folder, "src", name), "dummy");
  }
  await assert.rejects(run("share", folder), err => err.stderr.includes("explicit"));
  assert.equal(requests.length, 0);
  await run("share", folder, "--yes", "--only", "@reviewer", "--expires", "1d");
  const upload = requests[1][2];
  assert.deepEqual(upload.files.map(f => f.path), ["README.md", "repro-api.cjs", "repro-api.json", "src/main.ts"]);
  assert.deepEqual(upload.only, ["reviewer"]);
  assert.equal(upload.expires, "1d");
  await assert.rejects(run("share", folder, "--yes", "--only", "nobody"), err => /no personal account named @nobody/.test(err.stderr));
  await assert.rejects(run("share", folder, "--yes", "--only", "offline"), err => /Try again in a minute/.test(err.stderr));
  const cloud = await run("cloud");
  assert.match(cloud.stderr, /repro share <folder>/);
  requests.length = 0;
  await run("logout");
  assert.deepEqual(requests, [
    ["/api/d/revoke", "Bearer old", {}],
    ["/api/d/refresh", undefined, { refresh: "dummy" }],
    ["/api/d/revoke", "Bearer fresh", {}],
  ]);
  assert.equal(existsSync(saved), false);
  writeFileSync(saved, JSON.stringify({ url, access: "unavailable", refresh: "dummy", expires: 0 }));
  const local = await run("logout");
  assert.match(local.stderr, /revocation was not confirmed/);
  assert.equal(existsSync(saved), false);

  // Signing in again ends this computer's older sign-in, and keeps only the new one.
  const ended = async access => {
    writeFileSync(saved, JSON.stringify({ url, access, refresh: "dummy", expires: 4102444800 }));
    requests.length = 0;
    await run("login");
    assert.equal(JSON.parse(readFileSync(saved, "utf8")).access, "new");
    return requests.slice(2).map(([path, auth]) => [path, auth]);
  };
  const me = ["/api/d/me", "Bearer new"];
  assert.deepEqual(await ended("current"), [["/api/d/revoke", "Bearer current"], me]);
  assert.deepEqual(await ended("old"), [["/api/d/revoke", "Bearer old"], ["/api/d/refresh", undefined],
    ["/api/d/revoke", "Bearer fresh"], me]);
  assert.deepEqual(await ended("unavailable"), [["/api/d/revoke", "Bearer unavailable"], me]);
} finally {
  server.close();
}
