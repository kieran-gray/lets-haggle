import type { EntryEnv } from "./env";

interface TurnstileResponse {
  success?: boolean;
  hostname?: string;
  action?: string;
}

const MAX_TOKEN_BYTES = 2048;
const encoder = new TextEncoder();

export async function verifyTurnstile(
  env: EntryEnv,
  token: string,
  origin: string,
  ip: string | null,
): Promise<boolean> {
  if (encoder.encode(token).byteLength > MAX_TOKEN_BYTES) return false;
  try {
    const response = await fetch(env.CLOUDFLARE_SITEVERIFY_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        secret: env.CLOUDFLARE_TURNSTILE_SECRET_KEY,
        response: token,
        ...(ip ? { remoteip: ip } : {}),
      }),
    });
    if (!response.ok) return false;
    const result = (await response.json()) as TurnstileResponse;
    return (
      result.success === true &&
      result.action === "haggle-session" &&
      result.hostname === new URL(origin).hostname
    );
  } catch {
    return false;
  }
}
