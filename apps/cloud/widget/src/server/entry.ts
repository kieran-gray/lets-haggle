import type { PublicOffer } from "../contracts";
import {
  GRANT_TTL_SECONDS,
  PARTICIPANT_TTL_SECONDS,
  type BootstrapGrant,
  type ParticipantClaims,
} from "./contracts";
import {
  decodeBase64url,
  encrypt,
  hmac,
  randomToken,
  sha256,
  sign,
  verify,
} from "./crypto";
import { entryConfigured, type HaggleEnv } from "./env";
import { controlPlane, exactOrigin, cors, json } from "./http";
import { verifyTurnstile } from "./turnstile";

function organisationFromOfferId(offerId: string): string | null {
  const match = offerId.match(
    /^ofr_(?:live|test)\.([A-Za-z0-9_-]+)\.[A-Za-z0-9_-]+$/,
  );
  if (!match) return null;
  try {
    return new TextDecoder().decode(decodeBase64url(match[1]));
  } catch {
    return null;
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
  return `${visible}${"*".repeat(
    Math.max(1, Math.min(6, local.length - visible.length)),
  )}@${domain}`;
}

export async function bootstrap(
  request: Request,
  env: HaggleEnv,
): Promise<Response> {
  const origin = exactOrigin(request);
  if (!origin) return new Response("Origin is required", { status: 403 });
  if (request.method === "OPTIONS")
    return new Response(null, { status: 204, headers: cors(origin) });
  if (!entryConfigured(env))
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
  if (!entryConfigured(env))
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
  const participantId = `cus_${await hmac(
    env.HAGGLE_TOKEN_SECRET,
    `participant:${grant.nonce}`,
  )}`;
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
        request_id: `req_${await hmac(
          env.HAGGLE_TOKEN_SECRET,
          `request:${grant.nonce}`,
        )}`,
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
