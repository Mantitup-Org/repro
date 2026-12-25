import { call } from "./client.js";

export async function login(user, password) {
  const { data } = await call("POST", "/login", { body: { user, password } });
  return { user, token: data.accessToken, since: Date.now() };
}
