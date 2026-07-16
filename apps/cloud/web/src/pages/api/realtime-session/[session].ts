import type { APIContext } from "astro";
import { env } from "cloudflare:workers";
import { backendOrigin } from "@/lib/api";

const AUTH_PROTOCOL_PREFIX =
  "base64url.bearer.authorization.lets-haggle.app.";

export async function GET({ locals, params, request }: APIContext) {
  if (request.headers.get("upgrade")?.toLowerCase() !== "websocket")
    return new Response("Expected websocket", { status: 426 });
  const sessionId = params.session;
  if (!sessionId)
    return new Response("Session ID is required", { status: 400 });
  const auth = locals.auth();
  const token = await auth.getToken();
  if (!token || !auth.orgId)
    return new Response("Unauthorized", { status: 401 });
  const headers = new Headers(request.headers);
  const offered = headers.get("sec-websocket-protocol");
  headers.set(
    "sec-websocket-protocol",
    offered
      ? `${AUTH_PROTOCOL_PREFIX}${token}, ${offered}`
      : `${AUTH_PROTOCOL_PREFIX}${token}`,
  );
  for (const [key, value] of Object.entries(backendOrigin(env.PUBLIC_URL)))
    headers.set(key, value);
  return env.BACKEND.fetch(
    `http://internal/api/v1/connect-session/${encodeURIComponent(sessionId)}`,
    { method: "GET", headers },
  );
}
