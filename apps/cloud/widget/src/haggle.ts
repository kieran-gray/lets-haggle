interface KVNamespace {
  get(key: string): Promise<string | null>;
  put(
    key: string,
    value: string,
    options?: { expirationTtl?: number },
  ): Promise<void>;
  delete(key: string): Promise<void>;
}

interface Fetcher {
  fetch(input: string, init?: RequestInit): Promise<Response>;
}

export interface HaggleEnv {
  WIDGET_KV?: KVNamespace;
  CONTROL_PLANE?: Fetcher;
  HAGGLE_GATEWAY_SECRET?: string;
  HAGGLE_TOKEN_SECRET?: string;
  HAGGLE_CONTACT_ENCRYPTION_SECRET?: string;
  CLOUDFLARE_SITEVERIFY_URL?: string;
  CLOUDFLARE_TURNSTILE_SECRET_KEY?: string;
  CLOUDFLARE_TURNSTILE_SITE_KEY?: string;
}

interface PublicOfferItem {
  item_id: string;
  name: string;
  description?: string;
  unit_amount: number;
  quantity: number;
  required: boolean;
  customer_can_remove: boolean;
  customer_can_change_quantity: boolean;
  customer_can_suggest_unit_amount: boolean;
}

export interface PublicOffer {
  offer_id: string;
  config_version: number;
  name: string;
  merchant_display_name: string;
  currency: string;
  billing_mode: "one_time" | "subscription";
  billing_interval?: "month" | "year";
  checkout_mode: "stripe_hosted" | "merchant_managed";
  items: PublicOfferItem[];
  baseline_total: number;
  terms_version: string;
  terms_url: string;
  response_expectation_hours: number;
  theme: Record<string, string>;
}

interface BootstrapGrant {
  offer_id: string;
  organisation_id: string;
  origin: string;
  config_version: number;
  nonce: string;
  expires_at: number;
}

interface ParticipantClaims {
  session_id: string;
  organisation_id: string;
  participant_id: string;
  role: "customer";
  token_version: number;
  expires_at: number;
}

interface ResumeConfirmationClaims {
  session_id: string;
  resume_secret_hash: string;
  nonce: string;
  expires_at: number;
}

interface ResumeCustomerSessionResult {
  session_id: string;
  organisation_id: string;
  customer_participant_id: string;
  token_version: number;
}

interface TurnstileResponse {
  success?: boolean;
  hostname?: string;
  action?: string;
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const GRANT_TTL_SECONDS = 300;
const PARTICIPANT_TTL_SECONDS = 60 * 60;
const RESUME_CONFIRM_TTL_SECONDS = 10 * 60;
const MAX_TURNSTILE_TOKEN_BYTES = 2048;

function base64url(value: ArrayBuffer | Uint8Array): string {
  const bytes = value instanceof Uint8Array ? value : new Uint8Array(value);
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary)
    .replace(/\+/g, "-")
    .replace(/\//g, "_")
    .replace(/=+$/, "");
}

function decodeBase64url(value: string): Uint8Array {
  const padded = value
    .replace(/-/g, "+")
    .replace(/_/g, "/")
    .padEnd(Math.ceil(value.length / 4) * 4, "=");
  const binary = atob(padded);
  return Uint8Array.from(binary, (character) => character.charCodeAt(0));
}

function randomToken(bytes: number): string {
  return base64url(crypto.getRandomValues(new Uint8Array(bytes)));
}

async function hmac(secret: string, value: string): Promise<string> {
  const key = await crypto.subtle.importKey(
    "raw",
    encoder.encode(secret),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  return base64url(
    await crypto.subtle.sign("HMAC", key, encoder.encode(value)),
  );
}

async function sha256(value: string): Promise<string> {
  return base64url(
    await crypto.subtle.digest("SHA-256", encoder.encode(value)),
  );
}

function safeEqual(left: string, right: string): boolean {
  const leftBytes = encoder.encode(left);
  const rightBytes = encoder.encode(right);
  if (leftBytes.length !== rightBytes.length) return false;
  let difference = 0;
  for (let index = 0; index < leftBytes.length; index += 1)
    difference |= leftBytes[index] ^ rightBytes[index];
  return difference === 0;
}

async function sign<T>(payload: T, secret: string): Promise<string> {
  const body = base64url(encoder.encode(JSON.stringify(payload)));
  return `${body}.${await hmac(secret, body)}`;
}

async function verify<T>(token: string, secret: string): Promise<T | null> {
  const [body, signature, extra] = token.split(".");
  if (
    !body ||
    !signature ||
    extra ||
    !safeEqual(signature, await hmac(secret, body))
  )
    return null;
  try {
    return JSON.parse(decoder.decode(decodeBase64url(body))) as T;
  } catch {
    return null;
  }
}

async function encryptionKey(secret: string): Promise<CryptoKey> {
  const digest = await crypto.subtle.digest("SHA-256", encoder.encode(secret));
  return crypto.subtle.importKey("raw", digest, "AES-GCM", false, ["encrypt"]);
}

async function encrypt(secret: string, value: string): Promise<string> {
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const ciphertext = await crypto.subtle.encrypt(
    { name: "AES-GCM", iv },
    await encryptionKey(secret),
    encoder.encode(value),
  );
  return `v1.${base64url(iv)}.${base64url(ciphertext)}`;
}

function exactOrigin(request: Request): string | null {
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

function organisationFromOfferId(offerId: string): string | null {
  const match = offerId.match(
    /^ofr_(?:live|test)\.([A-Za-z0-9_-]+)\.[A-Za-z0-9_-]+$/,
  );
  if (!match) return null;
  try {
    return decoder.decode(decodeBase64url(match[1]));
  } catch {
    return null;
  }
}

function cors(origin: string): HeadersInit {
  return {
    "Access-Control-Allow-Origin": origin,
    "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
    "Access-Control-Allow-Headers": "Authorization, Content-Type",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
  };
}

function json(body: unknown, status: number, origin: string): Response {
  return Response.json(body, {
    status,
    headers: { ...cors(origin), "Cache-Control": "no-store" },
  });
}

function configured(env: HaggleEnv): env is HaggleEnv & {
  CONTROL_PLANE: Fetcher;
  WIDGET_KV: KVNamespace;
  HAGGLE_GATEWAY_SECRET: string;
  HAGGLE_TOKEN_SECRET: string;
  HAGGLE_CONTACT_ENCRYPTION_SECRET: string;
  CLOUDFLARE_TURNSTILE_SITE_KEY: string;
} {
  return Boolean(
    env.CONTROL_PLANE &&
    env.WIDGET_KV &&
    env.HAGGLE_GATEWAY_SECRET &&
    env.HAGGLE_TOKEN_SECRET &&
    env.HAGGLE_CONTACT_ENCRYPTION_SECRET &&
    env.CLOUDFLARE_TURNSTILE_SITE_KEY,
  );
}

function resumeConfigured(env: HaggleEnv): env is HaggleEnv & {
  CONTROL_PLANE: Fetcher;
  HAGGLE_GATEWAY_SECRET: string;
  HAGGLE_TOKEN_SECRET: string;
} {
  return Boolean(
    env.CONTROL_PLANE && env.HAGGLE_GATEWAY_SECRET && env.HAGGLE_TOKEN_SECRET,
  );
}

async function controlPlane(
  env: HaggleEnv & { CONTROL_PLANE: Fetcher; HAGGLE_GATEWAY_SECRET: string },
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

async function verifyTurnstile(
  env: HaggleEnv,
  token: string,
  origin: string,
  ip: string | null,
): Promise<boolean> {
  if (
    !env.CLOUDFLARE_SITEVERIFY_URL ||
    !env.CLOUDFLARE_TURNSTILE_SECRET_KEY ||
    encoder.encode(token).byteLength > MAX_TURNSTILE_TOKEN_BYTES
  )
    return false;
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

function normalizeEmail(value: unknown): string | null {
  if (typeof value !== "string") return null;
  const trimmed = value.trim();
  const at = trimmed.lastIndexOf("@");
  if (at <= 0 || at === trimmed.length - 1 || trimmed.length > 254) return null;
  const local = trimmed.slice(0, at);
  const domain = trimmed.slice(at + 1).toLowerCase();
  if (
    local.length > 64 ||
    !/^[^\s@<>]+$/.test(local) ||
    !/^(?=.{1,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$/i.test(
      domain,
    )
  )
    return null;
  return `${local}@${domain}`;
}

function maskEmail(email: string): string {
  const [local, domain] = email.split("@");
  const visible = local.slice(0, Math.min(2, local.length));
  return `${visible}${"*".repeat(Math.max(1, Math.min(6, local.length - visible.length)))}@${domain}`;
}

export async function bootstrap(
  request: Request,
  env: HaggleEnv,
): Promise<Response> {
  const origin = exactOrigin(request);
  if (!origin) return new Response("Origin is required", { status: 403 });
  if (request.method === "OPTIONS")
    return new Response(null, { status: 204, headers: cors(origin) });
  if (!configured(env))
    return json({ message: "Haggle entry is not configured" }, 503, origin);
  let offerId = "";
  try {
    const body = (await request.json()) as { offer_id?: unknown };
    if (typeof body.offer_id === "string") offerId = body.offer_id;
  } catch {
    return json({ message: "Offer request is not valid" }, 400, origin);
  }
  const organisationId = organisationFromOfferId(offerId);
  if (!organisationId) return json({ message: "Offer not found" }, 404, origin);
  const upstream = await controlPlane(env, "/api/v1/internal/embed", {
    offer_id: offerId,
    origin,
  });
  if (!upstream.ok)
    return json({ message: await upstream.text() }, upstream.status, origin);
  const offer = (await upstream.json()) as PublicOffer;
  const grant: BootstrapGrant = {
    offer_id: offer.offer_id,
    organisation_id: organisationId,
    origin,
    config_version: offer.config_version,
    nonce: randomToken(16),
    expires_at: Math.floor(Date.now() / 1000) + GRANT_TTL_SECONDS,
  };
  await env.WIDGET_KV.put(`haggle:grant:${grant.nonce}`, "ready", {
    expirationTtl: GRANT_TTL_SECONDS,
  });
  return json(
    {
      offer,
      grant: await sign(grant, env.HAGGLE_TOKEN_SECRET),
      turnstile: { sitekey: env.CLOUDFLARE_TURNSTILE_SITE_KEY },
    },
    200,
    origin,
  );
}

export async function createSession(
  request: Request,
  env: HaggleEnv,
): Promise<Response> {
  const origin = exactOrigin(request);
  if (!origin) return new Response("Origin is required", { status: 403 });
  if (request.method === "OPTIONS")
    return new Response(null, { status: 204, headers: cors(origin) });
  if (!configured(env))
    return json({ message: "Haggle entry is not configured" }, 503, origin);
  let body: { grant?: unknown; email?: unknown; token?: unknown };
  try {
    body = (await request.json()) as typeof body;
  } catch {
    return json({ message: "Session request is not valid" }, 400, origin);
  }
  if (typeof body.grant !== "string" || typeof body.token !== "string")
    return json({ message: "Session request is not valid" }, 400, origin);
  const grant = await verify<BootstrapGrant>(
    body.grant,
    env.HAGGLE_TOKEN_SECRET,
  );
  const now = Math.floor(Date.now() / 1000);
  if (
    !grant ||
    grant.origin !== origin ||
    grant.expires_at < now ||
    (await env.WIDGET_KV.get(`haggle:grant:${grant.nonce}`)) !== "ready"
  )
    return json(
      { message: "Open the offer again before continuing" },
      409,
      origin,
    );
  const email = normalizeEmail(body.email);
  if (!email)
    return json({ message: "Enter a valid contact email" }, 400, origin);
  if (
    !(await verifyTurnstile(
      env,
      body.token,
      origin,
      request.headers.get("CF-Connecting-IP"),
    ))
  )
    return json(
      { message: "Verification could not be confirmed" },
      403,
      origin,
    );

  const sessionId = `hgl_live.${grant.nonce}`;
  const participantId = `cus_${await hmac(env.HAGGLE_TOKEN_SECRET, `participant:${grant.nonce}`)}`;
  const resumeSecret = await hmac(
    env.HAGGLE_TOKEN_SECRET,
    `resume:${grant.nonce}`,
  );
  const command = {
    type: "SessionRequest",
    payload: {
      type: "RequestHaggleSession",
      payload: {
        organisation_id: grant.organisation_id,
        request_id: `req_${await hmac(env.HAGGLE_TOKEN_SECRET, `request:${grant.nonce}`)}`,
        offer_id: grant.offer_id,
        expected_config_version: grant.config_version,
        origin,
        session_id: sessionId,
        customer_participant_id: participantId,
        customer_contact_email_ciphertext: await encrypt(
          env.HAGGLE_CONTACT_ENCRYPTION_SECRET,
          email,
        ),
        customer_contact_display: maskEmail(email),
        customer_email_hmac: await hmac(env.HAGGLE_TOKEN_SECRET, email),
        customer_resume_secret_ciphertext: await encrypt(
          env.HAGGLE_CONTACT_ENCRYPTION_SECRET,
          resumeSecret,
        ),
        customer_resume_secret_hash: await sha256(resumeSecret),
      },
    },
  };
  const upstream = await controlPlane(
    env,
    "/api/v1/internal/session-requests",
    command,
  );
  if (!upstream.ok)
    return json({ message: await upstream.text() }, upstream.status, origin);
  await env.WIDGET_KV.delete(`haggle:grant:${grant.nonce}`);
  const claims: ParticipantClaims = {
    session_id: sessionId,
    organisation_id: grant.organisation_id,
    participant_id: participantId,
    role: "customer",
    token_version: 1,
    expires_at: now + PARTICIPANT_TTL_SECONDS,
  };
  return json(
    {
      session_id: sessionId,
      participant_token: await sign(claims, env.HAGGLE_TOKEN_SECRET),
    },
    202,
    origin,
  );
}

async function participant(
  request: Request,
  env: HaggleEnv,
  sessionId: string,
): Promise<ParticipantClaims | null> {
  if (!env.HAGGLE_TOKEN_SECRET) return null;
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
  if (!configured(env))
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
  if (!configured(env))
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
    `https://control.internal/api/v1/internal/haggles/${encodeURIComponent(sessionId)}/connect`,
    { headers },
  );
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/\"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function resumeDocument(content: string): Response {
  return new Response(
    `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Return to your haggle</title><style>html{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;background:#f1ece2;color:#24231f}body{margin:0;min-height:100vh;display:grid;place-items:center;padding:24px;box-sizing:border-box}.card{width:min(520px,100%);border:1px solid #d9d0c1;background:#fbf8f1;padding:28px;box-sizing:border-box;border-radius:4px}.mark{width:56px;height:14px;background:linear-gradient(90deg,#315f73 0 38%,transparent 38% 46%,#24231f 46% 54%,transparent 54% 62%,#87682f 62% 100%)}h1{font-size:26px;letter-spacing:-.05em;margin:24px 0 10px}p{line-height:1.6;color:#666158}button{width:100%;min-height:44px;margin-top:12px;border:1px solid #315f73;border-radius:4px;background:#315f73;color:#fbf8f1;font:inherit;font-weight:700;cursor:pointer}small{display:block;margin-top:16px;color:#777066;line-height:1.5}</style></head><body>${content}</body></html>`,
    {
      headers: {
        "Content-Type": "text/html; charset=utf-8",
        "Cache-Control": "no-store",
        "Content-Security-Policy":
          "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        "Referrer-Policy": "no-referrer",
        "X-Content-Type-Options": "nosniff",
      },
    },
  );
}

export async function resumePage(
  request: Request,
  env: HaggleEnv,
  sessionId: string,
): Promise<Response> {
  if (request.method !== "GET")
    return new Response("Method not allowed", { status: 405 });
  if (!resumeConfigured(env))
    return resumeDocument(
      '<main class="card"><div class="mark"></div><h1>Return link unavailable</h1><p>Open the merchant offer again to continue.</p></main>',
    );
  const secret = new URL(request.url).searchParams.get("token") ?? "";
  if (
    !/^hgl_(?:live|test)\.[A-Za-z0-9_-]{16,}$/.test(sessionId) ||
    !/^[A-Za-z0-9_-]{32,128}$/.test(secret)
  )
    return resumeDocument(
      '<main class="card"><div class="mark"></div><h1>Return link not recognised</h1><p>Use the complete link from your Lets Haggle email.</p></main>',
    );
  const claims: ResumeConfirmationClaims = {
    session_id: sessionId,
    resume_secret_hash: await sha256(secret),
    nonce: randomToken(18),
    expires_at: Math.floor(Date.now() / 1000) + RESUME_CONFIRM_TTL_SECONDS,
  };
  const confirmation = await sign(claims, env.HAGGLE_TOKEN_SECRET);
  const action = `/resume/${encodeURIComponent(sessionId)}/confirm`;
  return resumeDocument(
    `<main class="card"><div class="mark"></div><h1>Return to your haggle</h1><p>This link restores the customer seat for this negotiation. It does not verify the contact address or create a new session.</p><form method="post" action="${escapeHtml(action)}"><input type="hidden" name="token" value="${escapeHtml(secret)}"><input type="hidden" name="confirmation" value="${escapeHtml(confirmation)}"><button type="submit">Continue to negotiation</button></form><small>The return link is consumed only after you press continue. This keeps email security scans from using it first.</small></main>`,
  );
}

export async function resumeSession(
  request: Request,
  env: HaggleEnv,
  sessionId: string,
): Promise<Response> {
  if (request.method !== "POST")
    return new Response("Method not allowed", { status: 405 });
  if (!resumeConfigured(env))
    return resumeDocument(
      '<main class="card"><div class="mark"></div><h1>Return link unavailable</h1><p>Open the merchant offer again to continue.</p></main>',
    );
  const origin = request.headers.get("Origin");
  if (origin && origin !== new URL(request.url).origin)
    return new Response("Cross-origin request blocked", { status: 403 });
  let form: FormData;
  try {
    form = await request.formData();
  } catch {
    return new Response("Resume request is not valid", { status: 400 });
  }
  const secret = String(form.get("token") ?? "");
  const confirmation = String(form.get("confirmation") ?? "");
  const claims = await verify<ResumeConfirmationClaims>(
    confirmation,
    env.HAGGLE_TOKEN_SECRET,
  );
  if (
    !claims ||
    claims.session_id !== sessionId ||
    claims.expires_at < Math.floor(Date.now() / 1000) ||
    !safeEqual(claims.resume_secret_hash, await sha256(secret))
  )
    return resumeDocument(
      '<main class="card"><div class="mark"></div><h1>Return link has ended</h1><p>Open the merchant offer again to start a new negotiation.</p></main>',
    );
  const upstream = await controlPlane(
    env,
    `/api/v1/internal/haggles/${encodeURIComponent(sessionId)}/resume`,
    {
      command_id: `resume:${claims.nonce}`,
      resume_secret_hash: claims.resume_secret_hash,
    },
  );
  if (!upstream.ok)
    return resumeDocument(
      '<main class="card"><div class="mark"></div><h1>Return link has already been used</h1><p>Use the active negotiation window or open the merchant offer again.</p></main>',
    );
  const resumed = (await upstream.json()) as ResumeCustomerSessionResult;
  const participant: ParticipantClaims = {
    session_id: resumed.session_id,
    organisation_id: resumed.organisation_id,
    participant_id: resumed.customer_participant_id,
    role: "customer",
    token_version: resumed.token_version,
    expires_at: Math.floor(Date.now() / 1000) + PARTICIPANT_TTL_SECONDS,
  };
  const data = JSON.stringify({
    session_id: resumed.session_id,
    participant_token: await sign(participant, env.HAGGLE_TOKEN_SECRET),
  }).replace(/</g, "\\u003c");
  return resumeDocument(
    `<main id="lh-resume-root"></main><script id="lh-resume-data" type="application/json">${data}</script><script type="module" src="/v1/resume.js"></script>`,
  );
}
