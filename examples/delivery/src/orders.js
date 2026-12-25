const API = process.env.API_URL ?? "http://127.0.0.1:4600";

async function signIn() {
  const response = await fetch(`${API}/login`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ user: "delivery", password: "correct-horse" }),
  });
  return (await response.json()).accessToken;
}

export async function findOrder(id) {
  const token = await signIn();
  const response = await fetch(`${API}/orders/${id}`, { headers: { authorization: `Bearer ${token}` } });
  if (!response.ok) throw new Error(`No order ${id}`);
  return response.json();
}
