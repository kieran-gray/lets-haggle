import { createHmac, randomUUID } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "node:http";

const directory = dirname(fileURLToPath(import.meta.url));
const port = 8790;
const webhookSecret = "local-demo-nango-webhook-secret";
const ownerOrigin = "http://localhost:4321";
const state = {
  ready: false,
  offers: [],
  owner_turn_count: 0,
  connectSessions: new Map(),
  checkoutSessions: new Map(),
  checkoutByKey: new Map(),
  mail: [],
  mailByKey: new Map(),
};

const products = [
  {
    id: "prod_demo_retainer",
    name: "Creative studio retainer",
    description: "A reserved senior creative team across the year.",
    active: true,
  },
  {
    id: "prod_demo_post",
    name: "Post-production allowance",
    description: "Editing, motion, sound, and delivery support.",
    active: true,
  },
  {
    id: "prod_demo_priority",
    name: "Priority turnaround",
    description: "A four-hour response window for urgent work.",
    active: true,
  },
  {
    id: "prod_demo_sprint",
    name: "Project sprint",
    description: "A focused two-week design and delivery engagement.",
    active: true,
  },
  {
    id: "prod_demo_campaign",
    name: "Campaign system",
    description: "One launch campaign with a reusable visual system.",
    active: true,
  },
  {
    id: "prod_demo_workshop",
    name: "Stakeholder workshop",
    description:
      "A facilitated half-day to align the brief and decision makers.",
    active: true,
  },
  {
    id: "prod_demo_testing",
    name: "Prototype testing",
    description: "One moderated testing round with a concise findings report.",
    active: true,
  },
  {
    id: "prod_demo_film",
    name: "Launch film",
    description: "A short launch film with edit, sound, and delivery masters.",
    active: true,
  },
  {
    id: "prod_demo_social",
    name: "Social rollout kit",
    description: "Channel-ready launch assets for the first social rollout.",
    active: true,
  },
];

const prices = [
  stripePrice("price_demo_retainer_once", "prod_demo_retainer", 650_000),
  stripePrice(
    "price_demo_retainer_month",
    "prod_demo_retainer",
    65_000,
    "month",
  ),
  stripePrice(
    "price_demo_retainer_year",
    "prod_demo_retainer",
    650_000,
    "year",
  ),
  stripePrice("price_demo_post", "prod_demo_post", 350_000),
  stripePrice("price_demo_priority", "prod_demo_priority", 200_000),
  stripePrice("price_demo_sprint", "prod_demo_sprint", 480_000),
  stripePrice("price_demo_campaign", "prod_demo_campaign", 840_000),
  stripePrice("price_demo_workshop", "prod_demo_workshop", 120_000),
  stripePrice("price_demo_testing", "prod_demo_testing", 160_000),
  stripePrice("price_demo_film", "prod_demo_film", 280_000),
  stripePrice("price_demo_social", "prod_demo_social", 180_000),
];

function stripePrice(id, product, unitAmount, interval) {
  return {
    id,
    product,
    active: true,
    currency: "gbp",
    unit_amount: unitAmount,
    type: interval ? "recurring" : "one_time",
    recurring: interval ? { interval, interval_count: 1 } : null,
    tax_behavior: "unspecified",
  };
}

function send(response, status, body, headers = {}) {
  response.writeHead(status, {
    "Cache-Control": "no-store",
    ...headers,
  });
  response.end(body);
}

function json(response, status, body) {
  send(response, status, JSON.stringify(body), {
    "Content-Type": "application/json; charset=utf-8",
  });
}

function html(response, status, body) {
  send(response, status, body, {
    "Content-Type": "text/html; charset=utf-8",
  });
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

async function requestBody(request) {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  return Buffer.concat(chunks).toString("utf8");
}

async function requestJson(request) {
  const body = await requestBody(request);
  return body ? JSON.parse(body) : {};
}

function nangoHeaders(request) {
  return {
    integration:
      request.headers["provider-config-key"] ??
      "stripe-app-sandbox-external-live",
    connection: request.headers["connection-id"] ?? "con_demo_northline",
  };
}

function permissionRow(name, detail, access) {
  return `<li><span><strong>${name}</strong><small>${detail}</small></span><b>${access}</b></li>`;
}

function authorizationPage(token, session) {
  const account =
    session?.tags?.organization_id === "org_demo_setup"
      ? "Northline Studio Setup"
      : "Northline Studio";
  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Connect Stripe · Local demo</title>
    <style>
      :root { color-scheme: light; font-family: Inter, ui-sans-serif, system-ui, sans-serif; color: #17221e; background: #f2efe8; }
      * { box-sizing: border-box; }
      body { margin: 0; min-height: 100vh; display: grid; place-items: center; padding: 28px; background: radial-gradient(circle at 50% 0, #fff 0, #f2efe8 50%); }
      main { width: min(580px, 100%); background: #fff; border: 1px solid #d9d7d0; border-radius: 18px; box-shadow: 0 24px 70px rgb(28 35 31 / 12%); overflow: hidden; }
      header { padding: 24px 28px; border-bottom: 1px solid #e4e1da; display: flex; align-items: center; justify-content: space-between; }
      .stripe { font-size: 22px; font-weight: 800; color: #635bff; letter-spacing: -.04em; }
      .demo { font: 700 11px/1 ui-monospace, monospace; text-transform: uppercase; letter-spacing: .08em; background: #f1efff; color: #4f46cf; padding: 8px 10px; border-radius: 999px; }
      section { padding: 30px 32px 32px; }
      h1 { margin: 0 0 10px; font: 700 28px/1.1 Georgia, serif; letter-spacing: -.025em; }
      p { margin: 0; color: #66706b; line-height: 1.55; }
      .account { margin: 24px 0 18px; padding: 15px 16px; border-radius: 10px; background: #f7f8f6; display: flex; align-items: center; gap: 12px; }
      .account i { width: 34px; height: 34px; display: grid; place-items: center; border-radius: 50%; background: #183e33; color: white; font-style: normal; font-weight: 700; }
      .account strong, .account small { display: block; }
      .account small { color: #7b827e; margin-top: 2px; }
      ul { list-style: none; padding: 0; margin: 0 0 24px; border-block: 1px solid #e8e5df; }
      li { padding: 13px 2px; display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid #eeeae4; }
      li:last-child { border: 0; }
      li strong, li small { display: block; }
      li strong { font-size: 14px; }
      li small { color: #79807c; margin-top: 3px; }
      li b { font: 700 10px/1 ui-monospace, monospace; text-transform: uppercase; letter-spacing: .08em; color: #3c6c5c; }
      button { width: 100%; border: 0; border-radius: 10px; padding: 15px 18px; background: #635bff; color: white; font: 750 15px/1 ui-sans-serif, system-ui; cursor: pointer; }
      button:hover { background: #5149ed; }
      footer { padding: 14px 32px 20px; text-align: center; color: #8a8e8b; font-size: 12px; }
    </style>
  </head>
  <body>
    <main>
      <header><span class="stripe">stripe</span><span class="demo">Local simulator</span></header>
      <section>
        <h1>Connect Lets Haggle</h1>
        <p>Lets Haggle will use your existing catalogue to prepare offers and create Stripe-hosted Checkout Sessions after an agreement.</p>
        <div class="account"><i>N</i><span><strong>${escapeHtml(account)}</strong><small>acct_demo_northline · Live mode simulation</small></span></div>
        <ul>
          ${permissionRow("Account details", "Confirm the connected merchant", "Read")}
          ${permissionRow("Products and prices", "List and re-sync the catalogue", "Read")}
          ${permissionRow("Checkout Sessions", "Create a handoff after acceptance", "Write")}
        </ul>
        <form action="/api/nango/authorize" method="post">
          <input type="hidden" name="token" value="${escapeHtml(token)}">
          <button type="submit">Connect Northline Studio</button>
        </form>
      </section>
      <footer>No money moves in this local demo. The permission boundary is production-shaped.</footer>
    </main>
  </body>
</html>`;
}

function completionPage(token, success, detail = "") {
  const message = success
    ? "Stripe connected. Your catalogue is syncing now."
    : detail || "Stripe could not be connected.";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>${success ? "Connected" : "Not connected"}</title>
  <style>body{margin:0;min-height:100vh;display:grid;place-items:center;background:#f2efe8;color:#17221e;font-family:Inter,system-ui,sans-serif}.card{width:min(440px,calc(100% - 40px));padding:44px;background:white;border:1px solid #d9d7d0;border-radius:18px;text-align:center;box-shadow:0 24px 70px #1c231f1f}.mark{width:54px;height:54px;margin:auto auto 20px;display:grid;place-items:center;border-radius:50%;background:${success ? "#dff2e9" : "#f7dfdc"};color:${success ? "#175c45" : "#9b342d"};font-size:25px}h1{font:700 27px/1.15 Georgia,serif;margin:0 0 10px}p{color:#6b736f;line-height:1.5;margin:0}</style></head>
  <body><div class="card"><div class="mark">${success ? "✓" : "!"}</div><h1>${success ? "Connection complete" : "Connection stopped"}</h1><p>${escapeHtml(message)}</p></div>
  <script>window.opener?.postMessage({type:"lh-demo-stripe-authorized",token:${JSON.stringify(token)},success:${success}},"${ownerOrigin}");setTimeout(()=>window.close(),900);</script></body></html>`;
}

function mailPage() {
  const rows = state.mail.length
    ? [...state.mail]
        .reverse()
        .map((message) => {
          const subject = message.subject ?? "Haggle update";
          const to = message.to ?? "owner@northline.demo";
          const body = message.text ?? message.html ?? "";
          const links = [...body.matchAll(/https?:\/\/[^\s<"]+/g)]
            .map(
              ([link]) =>
                `<a href="${escapeHtml(link)}">${escapeHtml(link)}</a>`,
            )
            .join("");
          return `<article><div><span>${escapeHtml(to)}</span><time>${escapeHtml(message.received_at)}</time></div><h2>${escapeHtml(subject)}</h2><pre>${escapeHtml(body)}</pre>${links ? `<nav>${links}</nav>` : ""}</article>`;
        })
        .join("")
    : `<div class="empty"><strong>The inbox is clear.</strong><p>Start a customer negotiation to see owner and customer notifications arrive here.</p></div>`;
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Demo inbox · Lets Haggle</title>
  <style>:root{font-family:Inter,system-ui,sans-serif;color:#17221e;background:#ebe9e2}*{box-sizing:border-box}body{margin:0}.bar{position:sticky;top:0;padding:18px 5vw;background:#173d32;color:white;display:flex;justify-content:space-between;align-items:center}.bar a{color:#d9eee6}main{width:min(900px,90vw);margin:42px auto}.k{font:700 11px/1 ui-monospace,monospace;letter-spacing:.1em;text-transform:uppercase;color:#6d766f}h1{font:700 42px/1 Georgia,serif;margin:10px 0 30px}article,.empty{background:white;border:1px solid #d7d4cc;padding:25px 28px;margin:0 0 15px;box-shadow:0 10px 30px #1b251f0d}article>div{display:flex;justify-content:space-between;color:#717975;font-size:12px}h2{font:700 21px/1.2 Georgia,serif;margin:15px 0}pre{white-space:pre-wrap;font:13px/1.6 ui-monospace,monospace;background:#f6f4ef;padding:18px;overflow:auto}nav a{display:block;color:#17634d;margin-top:8px;overflow-wrap:anywhere}.empty{padding:60px;text-align:center}.empty strong{font:700 25px Georgia,serif}.empty p{color:#6d746f}</style></head>
  <body><header class="bar"><strong>Lets Haggle · Demo inbox</strong><a href="/">Back to customer store</a></header><main><p class="k">Local delivery sink · ${state.mail.length} messages</p><h1>Every notification, visible.</h1>${rows}</main></body></html>`;
}

function checkoutPage(session) {
  const entries = [...session.params.entries()];
  const lineItems = entries.filter(([key]) =>
    key.endsWith("[price_data][product]"),
  );
  const rows = lineItems
    .map(([key, product]) => {
      const index = key.match(/\[(\d+)\]/)?.[1] ?? "0";
      const amount = Number(
        session.params.get(`line_items[${index}][price_data][unit_amount]`) ??
          0,
      );
      const quantity = Number(
        session.params.get(`line_items[${index}][quantity]`) ?? 1,
      );
      const found = products.find((item) => item.id === product);
      return `<li><span><strong>${escapeHtml(found?.name ?? product)}</strong><small>${quantity} × ${new Intl.NumberFormat("en-GB", { style: "currency", currency: "GBP" }).format(amount / 100)}</small></span><b>${new Intl.NumberFormat("en-GB", { style: "currency", currency: "GBP" }).format((amount * quantity) / 100)}</b></li>`;
    })
    .join("");
  const total = lineItems.reduce((sum, [key]) => {
    const index = key.match(/\[(\d+)\]/)?.[1] ?? "0";
    return (
      sum +
      Number(
        session.params.get(`line_items[${index}][price_data][unit_amount]`) ??
          0,
      ) *
        Number(session.params.get(`line_items[${index}][quantity]`) ?? 1)
    );
  }, 0);
  const agreement =
    session.params.get("metadata[haggle_agreement_id]") ?? "Agreement";
  const successUrl = session.params.get("success_url") ?? "/";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Checkout · Northline Studio</title>
  <style>:root{font-family:Inter,system-ui,sans-serif;color:#22231f;background:#f6f1e7}*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;grid-template-columns:minmax(0,1.2fr) minmax(320px,.8fr)}.summary{padding:8vh 8vw;background:#fffaf0}.handoff{padding:8vh 6vw;background:#315f73;color:#fffaf0}.brand{font:700 11px ui-monospace,monospace;letter-spacing:.12em;text-transform:uppercase}.demo{display:inline-block;margin-left:10px;padding:5px 7px;border:1px solid #fffaf066;font:700 9px ui-monospace,monospace;letter-spacing:.1em;text-transform:uppercase}h1{font:700 clamp(36px,5vw,64px)/1 Georgia,serif;letter-spacing:-.04em;margin:56px 0 12px}.agreement{color:#6f7772;font:11px ui-monospace,monospace;overflow-wrap:anywhere}ul{list-style:none;margin:38px 0 25px;padding:0;border-block:1px solid #d5ccbc}li{display:flex;justify-content:space-between;align-items:center;gap:24px;padding:16px 0;border-bottom:1px solid #d5ccbc}li:last-child{border:0}li strong,li small{display:block}li small{color:#747b77;margin-top:5px}.total{display:flex;justify-content:space-between;align-items:baseline;gap:20px;font-size:18px}.total strong{font:700 30px ui-monospace,monospace}.handoff h2{font:700 30px/1.1 Georgia,serif;margin:56px 0 14px}.handoff p{color:#fffaf0b3;line-height:1.6}.return{display:block;width:100%;margin-top:28px;padding:15px 18px;border:1px solid #fffaf0;background:#fffaf0;color:#22231f;text-align:center;text-decoration:none;font-weight:750}.boundary{margin-top:18px;padding-top:18px;border-top:1px solid #fffaf03d;color:#fffaf099;font-size:12px;line-height:1.55}@media(max-width:720px){body{grid-template-columns:1fr}.summary,.handoff{padding:48px 8vw}h1,.handoff h2{margin-top:32px}}</style></head>
  <body><section class="summary"><span class="brand">Northline Checkout</span><span class="demo">Local handoff</span><h1>Exact agreement</h1><p class="agreement">${escapeHtml(agreement)}</p><ul>${rows}</ul><div class="total"><span>Total</span><strong>${new Intl.NumberFormat("en-GB", { style: "currency", currency: "GBP" }).format(total / 100)}</strong></div></section>
  <section class="handoff"><span class="brand">Payment handoff</span><h2>The agreed package arrived intact.</h2><p>In production, the merchant's Stripe-hosted Checkout starts here.</p><a class="return" href="${escapeHtml(successUrl)}">Return to Northline Studio</a><div class="boundary">Lets Haggle stops at Checkout ready. Northline owns payment, receipts, fulfilment, refunds, and webhooks.</div></section></body></html>`;
}

async function deliverNangoWebhook(session) {
  const provider =
    session.allowed_integrations?.[0] ?? "stripe-app-sandbox-external-live";
  const connectionId = `con_${session.tags.stripe_connection_id.replaceAll("-", "").slice(0, 20)}`;
  const body = JSON.stringify({
    type: "auth",
    operation: "creation",
    success: true,
    connectionId,
    providerConfigKey: provider,
    tags: session.tags,
  });
  const signature = createHmac("sha256", webhookSecret)
    .update(body)
    .digest("hex");
  for (let attempt = 0; attempt < 30; attempt += 1) {
    const response = await fetch(
      "http://127.0.0.1:8000/api/v1/stripe/nango/webhook",
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "X-Nango-Hmac-Sha256": signature,
        },
        body,
      },
    ).catch(() => null);
    if (response?.ok) return;
    await new Promise((resolve) => setTimeout(resolve, 120));
  }
  throw new Error("The local control plane did not accept the Stripe callback");
}

async function handle(request, response) {
  const url = new URL(request.url, `http://${request.headers.host}`);

  if (request.method === "GET" && url.pathname === "/") {
    return html(
      response,
      200,
      await readFile(join(directory, "merchant.html"), "utf8"),
    );
  }
  if (request.method === "GET" && url.pathname === "/merchant.js") {
    return send(response, 200, await readFile(join(directory, "merchant.js")), {
      "Content-Type": "text/javascript; charset=utf-8",
    });
  }
  if (request.method === "GET" && url.pathname === "/demo.css") {
    return send(response, 200, await readFile(join(directory, "demo.css")), {
      "Content-Type": "text/css; charset=utf-8",
    });
  }
  if (request.method === "GET" && url.pathname === "/health") {
    return json(response, 200, { ok: true, ready: state.ready });
  }
  if (request.method === "GET" && url.pathname === "/api/state") {
    return json(response, 200, {
      ready: state.ready,
      offers: state.offers,
      owner_turn_count: state.owner_turn_count,
    });
  }
  if (request.method === "POST" && url.pathname === "/api/state") {
    const update = await requestJson(request);
    state.ready = Boolean(update.ready);
    state.offers = Array.isArray(update.offers) ? update.offers : state.offers;
    state.owner_turn_count = Number(
      update.owner_turn_count ?? state.owner_turn_count,
    );
    return json(response, 200, { ok: true });
  }

  if (request.method === "POST" && url.pathname === "/nango/connect/sessions") {
    const payload = await requestJson(request);
    const token = `demo_nango_${randomUUID()}`;
    state.connectSessions.set(token, payload);
    return json(response, 200, { data: { token } });
  }
  if (
    request.method === "POST" &&
    url.pathname === "/nango/connect/sessions/reconnect"
  ) {
    const payload = await requestJson(request);
    const token = `demo_nango_${randomUUID()}`;
    state.connectSessions.set(token, {
      tags: {
        end_user_id: "user_demo_owner",
        organization_id: "org_demo_northline",
        stripe_connection_id: payload.connection_id?.replace(/^con_/, "") ?? "",
        stripe_environment: "live",
      },
      allowed_integrations: [payload.integration_id],
    });
    return json(response, 200, { data: { token } });
  }
  if (request.method === "GET" && url.pathname === "/nango/proxy/v1/account") {
    nangoHeaders(request);
    return json(response, 200, {
      id: "acct_demo_northline",
      business_profile: { name: "Northline Studio" },
      email: "owner@northline.demo",
    });
  }
  if (request.method === "GET" && url.pathname === "/nango/proxy/v1/products") {
    nangoHeaders(request);
    return json(response, 200, { data: products, has_more: false });
  }
  if (request.method === "GET" && url.pathname === "/nango/proxy/v1/prices") {
    nangoHeaders(request);
    return json(response, 200, { data: prices, has_more: false });
  }
  if (
    request.method === "POST" &&
    url.pathname === "/nango/proxy/v1/checkout/sessions"
  ) {
    const params = new URLSearchParams(await requestBody(request));
    const key =
      request.headers["nango-proxy-idempotency-key"] ??
      request.headers["idempotency-key"] ??
      randomUUID();
    let id = state.checkoutByKey.get(key);
    if (!id) {
      id = `cs_demo_${randomUUID().replaceAll("-", "").slice(0, 22)}`;
      state.checkoutByKey.set(key, id);
      state.checkoutSessions.set(id, { id, key, params });
    }
    return json(response, 200, {
      id,
      url: `http://localhost:${port}/checkout/${id}`,
    });
  }

  if (request.method === "GET" && url.pathname === "/stripe/authorize") {
    const token = url.searchParams.get("token") ?? "";
    const session = state.connectSessions.get(token);
    return session
      ? html(response, 200, authorizationPage(token, session))
      : html(
          response,
          404,
          completionPage(
            token,
            false,
            "This authorization session has expired.",
          ),
        );
  }
  if (request.method === "POST" && url.pathname === "/api/nango/authorize") {
    const params = new URLSearchParams(await requestBody(request));
    const token = params.get("token") ?? "";
    const session = state.connectSessions.get(token);
    if (!session)
      return html(
        response,
        404,
        completionPage(token, false, "This authorization session has expired."),
      );
    try {
      await deliverNangoWebhook(session);
      return html(response, 200, completionPage(token, true));
    } catch (error) {
      return html(response, 502, completionPage(token, false, error.message));
    }
  }

  if (request.method === "POST" && url.pathname === "/turnstile/siteverify") {
    return json(response, 200, {
      success: true,
      action: "haggle-session",
      hostname: "localhost",
    });
  }
  if (request.method === "GET" && url.pathname.startsWith("/clerk/v1/users/")) {
    return json(response, 200, {
      id: "user_demo_owner",
      primary_email_address_id: "email_demo_owner",
      email_addresses: [
        {
          id: "email_demo_owner",
          email_address: "owner@northline.demo",
          verification: { status: "verified" },
        },
      ],
    });
  }
  if (
    request.method === "POST" &&
    url.pathname.endsWith("/email/sending/send")
  ) {
    const key =
      request.headers["x-idempotency-key"] ??
      request.headers["idempotency-key"] ??
      randomUUID();
    const existing = state.mailByKey.get(key);
    if (existing)
      return json(response, 200, { success: true, result: { id: existing } });
    const message = await requestJson(request);
    const id = `mail_demo_${state.mail.length + 1}`;
    message.received_at = new Date().toLocaleTimeString("en-GB");
    state.mail.push(message);
    state.mailByKey.set(key, id);
    return json(response, 200, { success: true, result: { id } });
  }
  if (request.method === "GET" && url.pathname === "/mail") {
    return html(response, 200, mailPage());
  }
  if (request.method === "GET" && url.pathname.startsWith("/checkout/")) {
    const id = url.pathname.split("/").at(-1);
    const session = state.checkoutSessions.get(id);
    return session
      ? html(response, 200, checkoutPage(session))
      : html(response, 404, "<h1>Checkout Session not found</h1>");
  }
  if (request.method === "GET" && url.pathname === "/terms") {
    return html(
      response,
      200,
      "<!doctype html><html><head><title>Northline terms</title></head><body style='max-width:720px;margin:80px auto;font:16px/1.6 system-ui'><h1>Northline Studio demo terms</h1><p>One exact proposal is reserved for 48 hours. Payment, fulfilment, and refunds remain the merchant’s responsibility.</p><p><a href='/'>Return to the programme</a></p></body></html>",
    );
  }
  if (request.method === "GET" && url.pathname === "/checkout/return") {
    return html(
      response,
      200,
      "<!doctype html><html><head><title>Handoff complete</title></head><body style='min-height:100vh;display:grid;place-items:center;background:#173d32;color:white;font:18px system-ui'><main style='text-align:center'><h1 style='font:48px Georgia'>Back with Northline.</h1><p>The merchant now owns payment state and fulfilment.</p><a href='/' style='color:#cfe9df'>Return to programmes</a></main></body></html>",
    );
  }

  return json(response, 404, { error: "Not found" });
}

const server = createServer((request, response) => {
  handle(request, response).catch((error) => {
    console.error(error);
    json(response, 500, { error: "Local demo service failed" });
  });
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Merchant demo  http://localhost:${port}`);
});

for (const signal of ["SIGINT", "SIGTERM"]) {
  process.on(signal, () => server.close(() => process.exit(0)));
}
