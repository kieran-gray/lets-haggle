import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { sign } from "./server/crypto";
import worker from "./worker";

const ORIGIN = "https://merchant.example";
const OFFER_ID = "ofr_test.b3JnXzE.demo";
const SESSION_ID = "hgl_live.AAAAAAAAAAAAAAAAAAAAAA";
const RESUME_SECRET = "R".repeat(43);

const offer = {
  offer_id: OFFER_ID,
  config_version: 4,
  name: "Growth plan",
  merchant_display_name: "Acme",
  currency: "gbp",
  billing_mode: "subscription",
  billing_interval: "month",
  checkout_mode: "stripe_hosted",
  items: [
    {
      item_id: "seats",
      name: "Team seats",
      unit_amount: 1_000,
      quantity: 10,
      required: true,
      customer_can_remove: false,
      customer_can_change_quantity: true,
      customer_can_suggest_unit_amount: true,
    },
  ],
  baseline_total: 10_000,
  terms_url: "https://merchant.example/terms",
  response_expectation_hours: 24,
};

function makeEnv(
  controlPlane: (url: string, init?: RequestInit) => Promise<Response>,
) {
  const values = new Map<string, string>();
  return {
    values,
    env: {
      WIDGET_KV: {
        get: async (key: string) => values.get(key) ?? null,
        put: async (key: string, value: string) => {
          values.set(key, value);
        },
        delete: async (key: string) => {
          values.delete(key);
        },
      },
      CONTROL_PLANE: { fetch: controlPlane },
      HAGGLE_GATEWAY_SECRET: "gateway-secret",
      HAGGLE_TOKEN_SECRET: "token-secret",
      HAGGLE_CONTACT_ENCRYPTION_SECRET: "contact-secret",
      CLOUDFLARE_SITEVERIFY_URL: "https://turnstile.example/siteverify",
      CLOUDFLARE_TURNSTILE_SECRET_KEY: "turnstile-secret",
      CLOUDFLARE_TURNSTILE_SITE_KEY: "turnstile-site-key",
    },
  };
}

function request(path: string, init: RequestInit = {}): Request {
  const headers = new Headers(init.headers);
  headers.set("Origin", ORIGIN);
  return new Request(`https://haggle.example${path}`, { ...init, headers });
}

function decodeClaims(token: string): Record<string, unknown> {
  const body = token.split(".")[0].replace(/-/g, "+").replace(/_/g, "/");
  const padded = body.padEnd(Math.ceil(body.length / 4) * 4, "=");
  const bytes = Uint8Array.from(atob(padded), (character) =>
    character.charCodeAt(0),
  );
  return JSON.parse(new TextDecoder().decode(bytes)) as Record<string, unknown>;
}

beforeEach(() => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      Response.json({
        success: true,
        hostname: "merchant.example",
        action: "haggle-session",
      }),
    ),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("haggle bootstrap and entry", () => {
  it("fails closed before bootstrap when an entry secret is missing", async () => {
    const control = vi.fn(async () => Response.json(offer));
    const { env } = makeEnv(control);
    const response = await worker.fetch(
      request("/v1/embed/bootstrap", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ offer_id: OFFER_ID }),
      }),
      {
        ...env,
        CLOUDFLARE_TURNSTILE_SECRET_KEY: undefined,
      } as never,
    );
    expect(response.status).toBe(503);
    expect(control).not.toHaveBeenCalled();
  });

  it("binds a single-use grant to the exact origin and freezes contact data", async () => {
    const calls: Array<{ url: string; body: unknown }> = [];
    const { env, values } = makeEnv(async (url, init) => {
      const body = JSON.parse(String(init?.body)) as unknown;
      calls.push({ url, body });
      if (url.endsWith("/api/v1/internal/embed")) return Response.json(offer);
      return Response.json({ session_id: SESSION_ID }, { status: 202 });
    });
    const bootstrap = await worker.fetch(
      request("/v1/embed/bootstrap", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ offer_id: OFFER_ID }),
      }),
      env as never,
    );
    expect(bootstrap.status).toBe(200);
    const opened = (await bootstrap.json()) as {
      grant: string;
      turnstile: { sitekey: string };
    };
    expect(opened.turnstile.sitekey).toBe("turnstile-site-key");
    expect(calls[0].body).toEqual({ offer_id: OFFER_ID, origin: ORIGIN });
    expect([...values.keys()]).toHaveLength(1);

    const created = await worker.fetch(
      request("/v1/haggles", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          grant: opened.grant,
          email: "Buyer@Example.com",
          token: "turnstile-token",
        }),
      }),
      env as never,
    );
    expect(created.status).toBe(202);
    const entry = (await created.json()) as {
      session_id: string;
      participant_token: string;
    };
    expect(entry.session_id).toMatch(/^hgl_live\./);
    const claims = decodeClaims(entry.participant_token);
    expect(claims).toMatchObject({
      session_id: entry.session_id,
      organisation_id: "org_1",
      role: "customer",
      token_version: 1,
    });
    const command = calls[1].body as {
      payload: { payload: Record<string, unknown> };
    };
    const payload = command.payload.payload;
    expect(payload.origin).toBe(ORIGIN);
    expect(payload.offer_id).toBe(OFFER_ID);
    expect(String(payload.customer_contact_email_ciphertext)).toMatch(/^v1\./);
    expect(String(payload.customer_contact_email_ciphertext)).not.toContain(
      "Buyer",
    );
    expect(String(payload.customer_resume_secret_ciphertext)).toMatch(/^v1\./);
    expect(values.size).toBe(0);

    const replay = await worker.fetch(
      request("/v1/haggles", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          grant: opened.grant,
          email: "buyer@example.com",
          token: "turnstile-token",
        }),
      }),
      env as never,
    );
    expect(replay.status).toBe(409);
  });

  it("does not issue a grant when the origin is not canonical HTTPS", async () => {
    const control = vi.fn(async () => Response.json(offer));
    const { env } = makeEnv(control);
    const response = await worker.fetch(
      new Request("https://haggle.example/v1/embed/bootstrap", {
        method: "POST",
        headers: {
          Origin: "http://merchant.example",
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ offer_id: OFFER_ID }),
      }),
      env as never,
    );
    expect(response.status).toBe(403);
    expect(control).not.toHaveBeenCalled();
  });

  it("routes concurrent grant use to the same session request identities", async () => {
    const commands: Array<Record<string, unknown>> = [];
    const { env } = makeEnv(async (url, init) => {
      if (url.endsWith("/api/v1/internal/embed")) return Response.json(offer);
      const command = JSON.parse(String(init?.body)) as {
        payload: { payload: Record<string, unknown> };
      };
      commands.push(command.payload.payload);
      return Response.json({ session_id: SESSION_ID }, { status: 202 });
    });
    env.WIDGET_KV.delete = async () => undefined;
    const bootstrap = await worker.fetch(
      request("/v1/embed/bootstrap", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ offer_id: OFFER_ID }),
      }),
      env as never,
    );
    const opened = (await bootstrap.json()) as { grant: string };
    const create = () =>
      worker.fetch(
        request("/v1/haggles", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            grant: opened.grant,
            email: "buyer@example.com",
            token: "turnstile-token",
          }),
        }),
        env as never,
      );
    const [first, second] = await Promise.all([create(), create()]);
    expect(first.status).toBe(202);
    expect(second.status).toBe(202);
    const firstEntry = (await first.json()) as { session_id: string };
    const secondEntry = (await second.json()) as { session_id: string };
    expect(secondEntry.session_id).toBe(firstEntry.session_id);
    expect(commands).toHaveLength(2);
    for (const field of [
      "session_id",
      "request_id",
      "customer_participant_id",
      "customer_email_hmac",
      "customer_resume_secret_hash",
    ]) {
      expect(commands[1][field]).toBe(commands[0][field]);
    }
  });
});

describe("participant command proxy", () => {
  it("returns the control-plane validation reason as JSON", async () => {
    const control = vi.fn(
      async () =>
        new Response("A proposal amount is outside the allowed range", {
          status: 400,
        }),
    );
    const { env } = makeEnv(control);
    const participantToken = await sign(
      {
        session_id: SESSION_ID,
        organisation_id: "org_1",
        participant_id: "cus_1",
        role: "customer",
        token_version: 1,
        expires_at: Math.floor(Date.now() / 1000) + 60,
      },
      env.HAGGLE_TOKEN_SECRET,
    );
    const response = await worker.fetch(
      request(`/v1/haggles/${SESSION_ID}/command`, {
        method: "POST",
        headers: {
          Authorization: `Bearer ${participantToken}`,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          type: "MakeCounterProposal",
          payload: {
            organisation_id: "",
            session_id: SESSION_ID,
            command_id: "counter_1",
            expected_session_version: 1,
            based_on_proposal_version: 1,
            proposal: { items: [], note: null },
          },
        }),
      }),
      env as never,
    );

    expect(response.status).toBe(400);
    expect(response.headers.get("Content-Type")).toContain("application/json");
    await expect(response.json()).resolves.toEqual({
      message: "A proposal amount is outside the allowed range",
    });
  });
});

describe("one-time customer return", () => {
  it.each([
    ["same-origin", "https://haggle.example"],
    ["opaque", "null"],
  ])(
    "leaves GET side-effect free and exchanges after %s confirmation",
    async (_originKind, origin) => {
      const control = vi.fn(async (_url: string, _init?: RequestInit) =>
        Response.json({
          session_id: SESSION_ID,
          organisation_id: "org_1",
          customer_participant_id: "cus_1",
          token_version: 2,
        }),
      );
      const { env } = makeEnv(control);
      const get = await worker.fetch(
        new Request(
          `https://haggle.example/resume/${SESSION_ID}?token=${RESUME_SECRET}`,
        ),
        env as never,
      );
      expect(get.status).toBe(200);
      const page = await get.text();
      expect(page).toContain("consumed only after you press continue");
      expect(control).not.toHaveBeenCalled();
      const confirmation = page.match(
        /name="confirmation" value="([^"]+)"/,
      )?.[1];
      expect(confirmation).toBeTruthy();

      const post = await worker.fetch(
        new Request(`https://haggle.example/resume/${SESSION_ID}/confirm`, {
          method: "POST",
          headers: {
            Origin: origin,
            "Content-Type": "application/x-www-form-urlencoded",
          },
          body: new URLSearchParams({
            token: RESUME_SECRET,
            confirmation: confirmation ?? "",
          }),
        }),
        env as never,
      );
      expect(post.status).toBe(200);
      const resumed = await post.text();
      expect(resumed).toContain("/v1/resume.js");
      expect(resumed).not.toContain(RESUME_SECRET);
      expect(control).toHaveBeenCalledOnce();
      const [, init] = control.mock.calls[0];
      const command = JSON.parse(String(init?.body)) as {
        command_id: string;
        resume_secret_hash: string;
      };
      expect(command.command_id).toMatch(/^resume:/);
      expect(command.resume_secret_hash).not.toBe(RESUME_SECRET);
      expect(
        decodeClaims(resumed.match(/"participant_token":"([^"]+)"/)?.[1] ?? ""),
      ).toMatchObject({
        session_id: SESSION_ID,
        participant_id: "cus_1",
        token_version: 2,
      });
    },
  );

  it("blocks an explicit foreign origin before consuming the return link", async () => {
    const control = vi.fn();
    const { env } = makeEnv(control);
    const post = await worker.fetch(
      new Request(`https://haggle.example/resume/${SESSION_ID}/confirm`, {
        method: "POST",
        headers: {
          Origin: "https://mail.example",
          "Content-Type": "application/x-www-form-urlencoded",
        },
        body: new URLSearchParams({
          token: RESUME_SECRET,
          confirmation: "unused",
        }),
      }),
      env as never,
    );

    expect(post.status).toBe(403);
    await expect(post.text()).resolves.toBe("Cross-origin request blocked");
    expect(control).not.toHaveBeenCalled();
  });
});
