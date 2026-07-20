import type { ParticipantClaims } from "./contracts";
import { verify } from "./crypto";
import { gatewayConfigured, type GatewayEnv, type HaggleEnv } from "./env";
import { controlPlane, cors, exactOrigin, json } from "./http";

async function participant(
  request: Request,
  env: GatewayEnv,
  sessionId: string,
): Promise<ParticipantClaims | null> {
  const authorization = request.headers.get("Authorization") ?? "";
  const token = authorization.match(/^Bearer\s+(.+)$/i)?.[1];
  if (!token) return null;
  const claims = await verify<ParticipantClaims>(
    token,
    env.HAGGLE_TOKEN_SECRET,
  );
  if (
    !claims ||
    claims.role !== "customer" ||
    claims.session_id !== sessionId ||
    claims.expires_at < Math.floor(Date.now() / 1000)
  )
    return null;
  return claims;
}

export async function sessionRequest(
  request: Request,
  env: HaggleEnv,
  sessionId: string,
  action: "query" | "command",
): Promise<Response> {
  const origin = exactOrigin(request);
  if (!origin) return new Response("Origin is required", { status: 403 });
  if (request.method === "OPTIONS")
    return new Response(null, { status: 204, headers: cors(origin) });
  if (!gatewayConfigured(env))
    return json({ message: "Haggle entry is not configured" }, 503, origin);
  const claims = await participant(request, env, sessionId);
  if (!claims)
    return json({ message: "Haggle access has expired" }, 401, origin);
  let payload: unknown;
  if (action === "query") {
    payload = {
      type: "HaggleSession",
      payload: {
        type: "GetCustomerHaggle",
        payload: {
          organisation_id: claims.organisation_id,
          session_id: sessionId,
        },
      },
    };
  } else {
    let command: unknown;
    try {
      command = await request.json();
    } catch {
      return json({ message: "Haggle command is not valid" }, 400, origin);
    }
    if (
      !command ||
      typeof command !== "object" ||
      Array.isArray(command) ||
      !("payload" in command) ||
      !command.payload ||
      typeof command.payload !== "object" ||
      Array.isArray(command.payload)
    )
      return json({ message: "Haggle command is not valid" }, 400, origin);
    command.payload = {
      ...command.payload,
      organisation_id: claims.organisation_id,
      session_id: sessionId,
    };
    payload = { type: "HaggleSession", payload: command };
  }
  const upstream = await controlPlane(
    env,
    `/api/v1/internal/haggles/${encodeURIComponent(sessionId)}/${action}`,
    {
      participant_id: claims.participant_id,
      token_version: claims.token_version,
      [action]: payload,
    },
  );
  if (!upstream.ok) {
    const message = await upstream.text();
    return json(
      { message: message || "The haggle could not be updated" },
      upstream.status,
      origin,
    );
  }
  const responseHeaders = new Headers(cors(origin));
  responseHeaders.set("Content-Type", "application/json");
  responseHeaders.set("Cache-Control", "no-store");
  return new Response(upstream.body, {
    status: upstream.status,
    headers: responseHeaders,
  });
}

export async function sessionWebSocket(
  request: Request,
  env: HaggleEnv,
  sessionId: string,
): Promise<Response> {
  if (!gatewayConfigured(env))
    return new Response("Haggle entry is not configured", { status: 503 });
  const protocols = (request.headers.get("Sec-WebSocket-Protocol") ?? "")
    .split(",")
    .map((value) => value.trim());
  const token = protocols
    .find((value) => value.startsWith("lh-token."))
    ?.slice(9);
  if (!token) return new Response("Haggle access is required", { status: 401 });
  const authenticated = new Request(request, {
    headers: { Authorization: `Bearer ${token}` },
  });
  const claims = await participant(authenticated, env, sessionId);
  if (!claims)
    return new Response("Haggle access has expired", { status: 401 });
  const headers = new Headers(request.headers);
  headers.set("X-Lets-Haggle-Gateway", env.HAGGLE_GATEWAY_SECRET);
  headers.set("X-Lets-Haggle-Organisation", claims.organisation_id);
  headers.set("X-Lets-Haggle-Participant", claims.participant_id);
  headers.set("X-Lets-Haggle-Token-Version", String(claims.token_version));
  headers.set("Sec-WebSocket-Protocol", "lets-haggle");
  return env.CONTROL_PLANE.fetch(
    `https://control.internal/api/v1/internal/haggles/${encodeURIComponent(
      sessionId,
    )}/connect`,
    { headers },
  );
}
