import type { APIContext } from "astro";
import { env } from "cloudflare:workers";
import { backendHeaders } from "@/lib/api";

export async function proxyAuthenticatedStripeNango(
  context: APIContext,
  action: "session" | "reconnect" | "abort",
) {
  const token = await context.locals.auth().getToken();
  if (!token) return new Response("Unauthorized", { status: 401 });

  const response = await env.BACKEND.fetch(
    `http://internal/api/v1/stripe/nango/${action}`,
    {
      method: "POST",
      headers: backendHeaders(token, env.PUBLIC_URL),
      body: await context.request.text(),
    },
  );
  const headers = new Headers();
  const contentType = response.headers.get("Content-Type");
  if (contentType) headers.set("Content-Type", contentType);
  return new Response(await response.text(), {
    status: response.status,
    headers,
  });
}
