import type { APIContext } from "astro";
import { env } from "cloudflare:workers";

export async function POST({ request }: APIContext) {
  const signature = request.headers.get("X-Nango-Hmac-Sha256") ?? "";
  const response = await env.BACKEND.fetch(
    "http://internal/api/v1/stripe/nango/webhook",
    {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-Nango-Hmac-Sha256": signature,
      },
      body: await request.text(),
    },
  );
  return new Response(await response.text(), { status: response.status });
}
