import type { GatewayEnv } from "./env";

export function exactOrigin(request: Request): string | null {
  const value = request.headers.get("Origin");
  if (!value || value === "null") return null;
  try {
    const parsed = new URL(value);
    const loopback =
      parsed.protocol === "http:" &&
      ["localhost", "127.0.0.1", "[::1]"].includes(parsed.hostname);
    if (
      parsed.origin !== value ||
      (parsed.protocol !== "https:" && !loopback) ||
      parsed.username ||
      parsed.password ||
      parsed.search ||
      parsed.hash ||
      parsed.pathname !== "/"
    )
      return null;
    return parsed.origin;
  } catch {
    return null;
  }
}

export function cors(origin: string): HeadersInit {
  return {
    "Access-Control-Allow-Origin": origin,
    "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
    "Access-Control-Allow-Headers": "Authorization, Content-Type",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
  };
}

export function json(body: unknown, status: number, origin: string): Response {
  return Response.json(body, {
    status,
    headers: { ...cors(origin), "Cache-Control": "no-store" },
  });
}

export async function controlPlane(
  env: GatewayEnv,
  path: string,
  body: unknown,
): Promise<Response> {
  return env.CONTROL_PLANE.fetch(`https://control.internal${path}`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-Lets-Haggle-Gateway": env.HAGGLE_GATEWAY_SECRET,
    },
    body: JSON.stringify(body),
  });
}
