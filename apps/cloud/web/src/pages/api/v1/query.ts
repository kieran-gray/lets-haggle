import type { APIContext } from "astro";
import { env } from "cloudflare:workers";
import { backendHeaders } from "@/lib/api";

export async function POST({ locals, request }: APIContext) {
  const auth = locals.auth();
  const token = await auth.getToken();
  if (!token) return new Response("Unauthorized", { status: 401 });

  const response = await env.BACKEND.fetch("http://internal/api/v1/query", {
    method: "POST",
    headers: backendHeaders(token, env.PUBLIC_URL),
    body: await request.text(),
  });

  if (!response.ok)
    return new Response(await response.text(), { status: response.status });
  return Response.json(await response.json());
}
