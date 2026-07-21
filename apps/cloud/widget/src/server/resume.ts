import {
  PARTICIPANT_TTL_SECONDS,
  RESUME_CONFIRM_TTL_SECONDS,
  type ParticipantClaims,
  type ResumeConfirmationClaims,
  type ResumeCustomerSessionResult,
} from "./contracts";
import { randomToken, safeEqual, sha256, sign, verify } from "./crypto";
import { gatewayConfigured, type HaggleEnv } from "./env";
import { controlPlane } from "./http";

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
  if (!gatewayConfigured(env))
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
  if (!gatewayConfigured(env))
    return resumeDocument(
      '<main class="card"><div class="mark"></div><h1>Return link unavailable</h1><p>Open the merchant offer again to continue.</p></main>',
    );
  const origin = request.headers.get("Origin");
  if (origin && origin !== "null" && origin !== new URL(request.url).origin)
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
