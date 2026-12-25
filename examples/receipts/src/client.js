const API_URL = process.env.API_URL ?? "http://127.0.0.1:4600";

export async function call(method, path, { token, body } = {}) {
  const headers = { "content-type": "application/json" };
  if (token) {
    headers.authorization = `Bearer ${token}`;
  }
  const response = await fetch(API_URL + path, {
    method,
    headers,
    body: body && JSON.stringify(body),
  });
  return { ok: response.ok, data: await response.json() };
}
