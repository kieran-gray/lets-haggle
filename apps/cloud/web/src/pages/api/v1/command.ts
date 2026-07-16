import type { APIContext } from "astro";
import { env } from "cloudflare:workers";
import { backendHeaders } from "@/lib/api";

export async function POST({ locals, request }: APIContext) {
  const auth = locals.auth();
  const token = await auth.getToken();
  if (!token) return new Response("Unauthorized", { status: 401 });

  const response = await env.BACKEND.fetch("http://internal/api/v1/command", {
    method: "POST",
    headers: backendHeaders(token, env.PUBLIC_URL),
    body: await request.text(),
  });

  const body = await response.text();
  const headers = new Headers();
  const contentType = response.headers.get("Content-Type");
  if (contentType) headers.set("Content-Type", contentType);
  return new Response(body || null, {
    status: response.status,
    headers,
  });
}
