import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";

const devDir = fileURLToPath(new URL(".", import.meta.url));
const distDir = join(devDir, "..", "dist");
const port = Number(process.env.PORT ?? 8788);

const mime = {
  ".js": "text/javascript",
  ".html": "text/html",
  ".css": "text/css",
  ".json": "application/json",
  ".woff2": "font/woff2",
};

const offer = {
  offer_id: "ofr_test.b3JnX2RlbW8.c3R1ZGlvX2FubnVhbA",
  config_version: 1,
  name: "Studio annual package",
  merchant_display_name: "Northline Studio",
  currency: "gbp",
  billing_mode: "one_time",
  checkout_mode: "stripe_hosted",
  items: [
    {
      item_id: "itm_studio",
      name: "Creative studio retainer",
      description: "Twelve planned production sessions",
      unit_amount: 650000,
      quantity: 1,
      required: true,
      customer_can_remove: false,
      customer_can_change_quantity: false,
      customer_can_suggest_unit_amount: true,
    },
    {
      item_id: "itm_post",
      name: "Post-production allowance",
      description: "Editing, colour, and delivery for the annual programme",
      unit_amount: 350000,
      quantity: 1,
      required: true,
      customer_can_remove: false,
      customer_can_change_quantity: false,
      customer_can_suggest_unit_amount: true,
    },
    {
      item_id: "itm_priority",
      name: "Priority turnaround",
      description: "Two-business-day delivery on selected projects",
      unit_amount: 200000,
      quantity: 0,
      required: false,
      customer_can_remove: true,
      customer_can_change_quantity: false,
      customer_can_suggest_unit_amount: true,
    },
  ],
  baseline_total: 1000000,
  terms_version: "2026-07",
  terms_url: "/demo-terms",
  response_expectation_hours: 4,
};

const sessions = new Map();
const now = () => new Date("2026-07-16T10:00:00.000Z").toISOString();

function proposal(version, proposer, items, note) {
  const included = items
    .filter((item) => item.included !== false)
    .map((item) => {
      const source = offer.items.find(
        (candidate) => candidate.item_id === item.item_id,
      );
      return {
        item_id: source.item_id,
        name: source.name,
        description: source.description,
        quantity: item.quantity,
        unit_amount: item.unit_amount,
        required: source.required,
      };
    });
  return {
    proposal_version: version,
    based_on_version: version === 1 ? null : version - 1,
    proposer,
    currency: offer.currency,
    billing_mode: offer.billing_mode,
    billing_interval: null,
    items: included,
    total: included.reduce(
      (sum, item) => sum + item.quantity * item.unit_amount,
      0,
    ),
    note,
    terms_version: offer.terms_version,
    terms_hash: `sha256:demo-terms-${version}`,
    created_at: now(),
  };
}

function actions(session) {
  if (session.lifecycle !== "active")
    return {
      make_counterproposal: false,
      accept_proposal: false,
      decline: false,
      close: false,
    };
  return {
    make_counterproposal: session.turn === "customer",
    accept_proposal:
      session.turn === "customer" &&
      session.current_proposal.proposer === "owner",
    decline: true,
    close: false,
  };
}

function view(session) {
  return { ...session, allowed_actions: actions(session) };
}

function openSession(email, notificationStatus) {
  const first = proposal(
    1,
    "owner",
    offer.items.map((item) => ({
      item_id: item.item_id,
      included: item.quantity > 0,
      quantity: item.quantity,
      unit_amount: item.unit_amount,
    })),
    "A complete annual production package.",
  );
  const session = {
    session_id: "hgl_demo_annual_studio",
    session_version: 1,
    merchant_display_name: offer.merchant_display_name,
    offer_name: offer.name,
    customer_contact_display: email.replace(/(^.).*(@.*$)/, "$1***$2"),
    contact_address_status: "unverified",
    lifecycle: "active",
    turn: "customer",
    current_proposal: first,
    offer_items: offer.items,
    proposal_ledger: [first],
    editable_constraints: offer.items.map((item) => ({
      item_id: item.item_id,
      customer_can_remove: item.customer_can_remove,
      customer_can_change_quantity: item.customer_can_change_quantity,
      customer_can_suggest_unit_amount: item.customer_can_suggest_unit_amount,
      unit_amount_increment: 1_000,
    })),
    agreement: null,
    checkout: null,
    customer_notification_status: notificationStatus,
    resume_link_available_at: now(),
    session_deadline: "2026-07-23T10:00:00.000Z",
    response_expectation_hours: 4,
  };
  sessions.set(session.session_id, session);
  return session;
}

function customerCommand(session, command) {
  if (command.type === "MakeCounterProposal") {
    const customer = proposal(
      session.proposal_ledger.length + 1,
      "customer",
      command.payload.proposal.items,
      "Could we meet closer to this figure?",
    );
    const ownerItems = customer.items.map((item) => ({
      item_id: item.item_id,
      included: true,
      quantity: item.quantity,
      unit_amount: Math.min(
        offer.items.find((candidate) => candidate.item_id === item.item_id)
          .unit_amount,
        Math.ceil((item.unit_amount * 1.04) / 5000) * 5000,
      ),
    }));
    const owner = proposal(
      customer.proposal_version + 1,
      "owner",
      ownerItems,
      "This keeps the full programme and is our best annual rate.",
    );
    session.proposal_ledger.push(customer, owner);
    session.current_proposal = owner;
    session.session_version += 2;
    session.turn = "customer";
    session.customer_notification_status = "accepted";
  } else if (command.type === "AcceptProposal") {
    session.session_version += 1;
    session.lifecycle = "agreed";
    session.turn = null;
    session.agreement = {
      agreement_id: `agr.${session.session_id}.${session.session_version}`,
      agreement_version: session.session_version,
      proposal: session.current_proposal,
      accepted_by: "customer",
      accepted_at: now(),
      terms_hash: session.current_proposal.terms_hash,
    };
    session.checkout = {
      mode: "stripe_hosted",
      status: "ready",
      checkout_url: "/demo-checkout",
      reason_code: null,
    };
  } else if (command.type === "DeclineHaggleSession") {
    session.session_version += 1;
    session.lifecycle = "declined";
    session.turn = null;
  }
  return view(session);
}

async function readBody(request) {
  let body = "";
  for await (const chunk of request) body += chunk;
  try {
    return JSON.parse(body || "{}");
  } catch {
    return {};
  }
}

function json(response, status, body) {
  response.writeHead(status, {
    "Content-Type": "application/json",
    "Cache-Control": "no-store",
  });
  response.end(JSON.stringify(body));
}

async function serveStatic(response, pathname) {
  const file = pathname.startsWith("/v1/")
    ? join(distDir, pathname.slice(1))
    : join(devDir, pathname === "/" ? "index.html" : pathname.slice(1));
  try {
    const body = await readFile(file);
    response.writeHead(200, {
      "Content-Type": mime[extname(file)] ?? "application/octet-stream",
    });
    response.end(body);
  } catch {
    response.writeHead(404, { "Content-Type": "text/plain" });
    response.end("Not found");
  }
}

const server = createServer(async (request, response) => {
  const url = new URL(request.url, `http://${request.headers.host}`);

  if (request.method === "POST" && url.pathname === "/v1/embed/bootstrap") {
    const recovery = request.headers.referer?.includes("recovery=notification");
    json(response, 200, {
      offer,
      grant: recovery ? "demo.notification-delay" : "demo.bootstrap.grant",
      turnstile: { sitekey: "local-demo-site-key" },
      realtime: false,
    });
    return;
  }

  if (request.method === "POST" && url.pathname === "/v1/haggles") {
    const body = await readBody(request);
    const session = openSession(
      body.email || "buyer@example.com",
      body.grant === "demo.notification-delay" ? "attention" : "accepted",
    );
    json(response, 200, {
      session_id: session.session_id,
      participant_token: "demo.participant.token",
    });
    return;
  }

  const sessionMatch = url.pathname.match(
    /^\/v1\/haggles\/([^/]+)\/(query|command)$/,
  );
  if (request.method === "POST" && sessionMatch) {
    const session = sessions.get(decodeURIComponent(sessionMatch[1]));
    if (!session) {
      json(response, 404, { message: "Negotiation not found" });
      return;
    }
    if (sessionMatch[2] === "query") {
      json(response, 200, view(session));
      return;
    }
    json(response, 200, customerCommand(session, await readBody(request)));
    return;
  }

  if (url.pathname === "/demo-terms") {
    response.writeHead(200, { "Content-Type": "text/plain" });
    response.end("Northline Studio demo terms, version 2026-07.");
    return;
  }

  if (url.pathname === "/demo-checkout") {
    response.writeHead(302, { Location: "/?checkout=complete" });
    response.end();
    return;
  }

  await serveStatic(response, url.pathname);
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Lets Haggle demo: http://localhost:${port}/?preview=entry`);
});
