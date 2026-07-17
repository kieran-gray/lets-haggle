import { randomUUID } from "node:crypto";

const controlPlane = "http://127.0.0.1:8000";
const widget = "http://127.0.0.1:8788";
const merchant = "http://localhost:8790";
const organisationId = "org_demo_northline";
const ownerHeaders = {
  Authorization: "Bearer demo-ready-token",
  "Content-Type": "application/json",
  Origin: "http://localhost:4321",
};
const customerHeaders = {
  "Content-Type": "application/json",
  Origin: merchant,
};

const programmeDefinitions = [
  {
    name: "Focused project sprint",
    description:
      "A senior team for two focused weeks, from a clear brief to presentation-ready delivery.",
    short_description: "Two weeks · one complete delivery",
    cadence: "One time",
    selections: [
      {
        product: "Project sprint",
        amount: 480_000,
        minimum: 410_000,
        required: true,
      },
    ],
  },
  {
    name: "Campaign launch system",
    description:
      "A launch idea, visual language, and channel-ready toolkit built as one reusable system.",
    short_description: "Campaign idea · launch toolkit",
    cadence: "One time",
    selections: [
      {
        product: "Campaign system",
        amount: 840_000,
        minimum: 720_000,
        required: true,
      },
    ],
  },
  {
    name: "Annual creative partnership",
    description:
      "A reserved creative team with production support and optional priority access for the work that shapes your year.",
    short_description: "Reserved team · production support",
    cadence: "Annual programme",
    selections: [
      {
        product: "Creative studio retainer",
        amount: 650_000,
        minimum: 550_000,
        required: true,
      },
      {
        product: "Post-production allowance",
        amount: 350_000,
        minimum: 300_000,
        required: true,
      },
      {
        product: "Priority turnaround",
        amount: 200_000,
        minimum: 150_000,
        required: false,
      },
    ],
  },
];

function envelope(aggregate, type, payload = {}) {
  return {
    type: aggregate,
    payload: {
      type,
      payload: { organisation_id: organisationId, ...payload },
    },
  };
}

async function fetchJson(url, init, label) {
  const response = await fetch(url, init);
  const text = await response.text();
  if (!response.ok) {
    throw new Error(`${label} returned ${response.status}: ${text}`);
  }
  return text ? JSON.parse(text) : undefined;
}

function ownerRequest(path, aggregate, type, payload) {
  return fetchJson(
    `${controlPlane}${path}`,
    {
      method: "POST",
      headers: ownerHeaders,
      body: JSON.stringify(envelope(aggregate, type, payload)),
    },
    `${aggregate}.${type}`,
  );
}

function ownerCommand(aggregate, type, payload) {
  return ownerRequest("/api/v1/command", aggregate, type, payload);
}

function ownerQuery(aggregate, type, payload) {
  return ownerRequest("/api/v1/query", aggregate, type, payload);
}

async function retry(label, operation, accept, attempts = 120) {
  let lastError;
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    try {
      const result = await operation();
      if (accept(result)) return result;
    } catch (error) {
      lastError = error;
    }
    await new Promise((resolve) => setTimeout(resolve, 150));
  }
  throw lastError ?? new Error(`${label} did not become ready`);
}

function catalogSelection(catalog, definition) {
  const product = catalog.products.find(
    (candidate) => candidate.name === definition.product,
  );
  if (!product)
    throw new Error(`Demo product ${definition.product} is missing`);
  const price = catalog.prices.find(
    (candidate) =>
      candidate.catalog_product_id === product.catalog_product_id &&
      candidate.price_type === "one_time" &&
      candidate.unit_amount === definition.amount,
  );
  if (!price)
    throw new Error(`Demo price for ${definition.product} is missing`);
  return { product, price };
}

function offerConfiguration(definition, connection, catalog) {
  const items = definition.selections.map((selection, index) => {
    const resolved = catalogSelection(catalog, selection);
    const itemId = `item_${index + 1}_${selection.product
      .toLowerCase()
      .replaceAll(/[^a-z0-9]+/g, "_")
      .replaceAll(/^_|_$/g, "")}`;
    return {
      item: {
        item_id: itemId,
        stripe_catalog_price_id: resolved.price.catalog_price_id,
        stripe_product_id: null,
        stripe_price_id: null,
        name: resolved.product.name,
        description: resolved.product.description,
        unit_amount: selection.amount,
        quantity: 1,
        required: selection.required,
      },
      policy: {
        item_id: itemId,
        customer_can_remove: !selection.required,
        minimum_quantity: 1,
        maximum_quantity: 1,
        customer_can_suggest_unit_amount: true,
        minimum_unit_amount: selection.minimum,
        maximum_unit_amount: selection.amount,
        unit_amount_increment: 5_000,
        depends_on: [],
      },
    };
  });
  return {
    name: definition.name,
    merchant_display_name: "Northline Studio",
    currency: "gbp",
    billing_mode: "one_time",
    billing_interval: null,
    checkout: {
      mode: "stripe_hosted",
      stripe_connection_id: connection.stripe_connection_id,
      stripe_connected_account_id: connection.stripe_account_id,
      success_url: `${merchant}/checkout/return`,
      cancel_url: merchant,
    },
    catalog_snapshot: items.map(({ item }) => item),
    policy: items.map(({ policy }) => policy),
    allowed_origins: [merchant],
    terms_version: "Northline demo · 2026-07",
    terms_url: `${merchant}/terms`,
    response_expectation_hours: 4,
    theme: {
      primary: "#173d32",
      surface: "#fffdf8",
      text: "#17221e",
      muted: "#6d756f",
      border: "#d7d3ca",
    },
  };
}

async function connectStripe() {
  const session = await fetchJson(
    `${controlPlane}/api/v1/stripe/nango/session`,
    {
      method: "POST",
      headers: ownerHeaders,
      body: JSON.stringify({ environment: "live" }),
    },
    "Stripe connect session",
  );
  const authorization = await fetch(`${merchant}/api/nango/authorize`, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded" },
    body: new URLSearchParams({ token: session.token }),
  });
  if (!authorization.ok) {
    throw new Error(
      `Stripe authorization returned ${authorization.status}: ${await authorization.text()}`,
    );
  }
  return retry(
    "Stripe catalog",
    () =>
      ownerQuery("Offer", "GetOfferWorkbench", {
        offer_id: null,
      }),
    (workbench) =>
      workbench.stripe_connections?.some(
        (connection) =>
          connection.state === "active" && connection.catalog?.state === "ready",
      ) &&
      workbench.stripe_catalogs?.some(
        (catalog) => catalog.state === "ready" && catalog.prices.length >= 7,
      ),
  );
}

async function createOffers(workbench) {
  const connection = workbench.stripe_connections.find(
    (candidate) => candidate.state === "active",
  );
  const catalog = workbench.stripe_catalogs.find(
    (candidate) =>
      candidate.stripe_connection_id === connection.stripe_connection_id,
  );
  const offers = [];
  for (const definition of programmeDefinitions) {
    const configuration = offerConfiguration(definition, connection, catalog);
    const created = await ownerCommand("Offer", "CreateOffer", {
      configuration,
    });
    await ownerCommand("Offer", "ActivateOffer", {
      offer_id: created.offer_id,
      expected_config_version: 1,
    });
    offers.push({ definition, offer_id: created.offer_id, configuration });
  }
  await retry(
    "Offer projections",
    () => ownerQuery("Offer", "ListOffers"),
    (projected) =>
      programmeDefinitions.every((definition) =>
        projected.some(
          (offer) =>
            offer.configuration.name === definition.name &&
            offer.lifecycle === "active",
        ),
      ),
  );
  return offers;
}

async function bootstrapCustomer(offerId, email) {
  const bootstrap = await fetchJson(
    `${widget}/v1/embed/bootstrap`,
    {
      method: "POST",
      headers: customerHeaders,
      body: JSON.stringify({ offer_id: offerId }),
    },
    "Customer bootstrap",
  );
  const entry = await fetchJson(
    `${widget}/v1/haggles`,
    {
      method: "POST",
      headers: customerHeaders,
      body: JSON.stringify({
        grant: bootstrap.grant,
        email,
        token: "local-demo-turnstile-token",
      }),
    },
    "Customer session",
  );
  const query = () =>
    fetchJson(
      `${widget}/v1/haggles/${encodeURIComponent(entry.session_id)}/query`,
      {
        method: "POST",
        headers: {
          ...customerHeaders,
          Authorization: `Bearer ${entry.participant_token}`,
        },
      },
      "Customer session query",
    );
  const command = (type, payload) =>
    fetchJson(
      `${widget}/v1/haggles/${encodeURIComponent(entry.session_id)}/command`,
      {
        method: "POST",
        headers: {
          ...customerHeaders,
          Authorization: `Bearer ${entry.participant_token}`,
        },
        body: JSON.stringify({
          type,
          payload: {
            organisation_id: "",
            session_id: entry.session_id,
            command_id: randomUUID(),
            ...payload,
          },
        }),
      },
      `Customer ${type}`,
    );
  const session = await retry(
    "Customer session projection",
    query,
    (candidate) => candidate?.session_id === entry.session_id,
  );
  return { session, query, command };
}

async function seedCustomerStories(offers) {
  const annual = offers.find(
    (offer) => offer.definition.name === "Annual creative partnership",
  );
  const pending = await bootstrapCustomer(
    annual.offer_id,
    "maya@fieldwork.example",
  );
  await pending.command("MakeCounterProposal", {
    expected_session_version: pending.session.session_version,
    based_on_proposal_version:
      pending.session.current_proposal.proposal_version,
    proposal: {
      items: pending.session.offer_items.map((item) => ({
        item_id: item.item_id,
        included: item.required,
        quantity: 1,
        unit_amount:
          item.name === "Creative studio retainer"
            ? 600_000
            : item.name === "Post-production allowance"
              ? 300_000
              : 200_000,
      })),
      note: "Could we meet at £9,000 without priority turnaround?",
    },
  });

  const sprint = offers.find(
    (offer) => offer.definition.name === "Focused project sprint",
  );
  const agreed = await bootstrapCustomer(
    sprint.offer_id,
    "alex@launchpad.example",
  );
  await agreed.command("AcceptProposal", {
    expected_session_version: agreed.session.session_version,
    proposal_version: agreed.session.current_proposal.proposal_version,
    terms_hash: agreed.session.current_proposal.terms_hash,
  });
  await retry(
    "Demo Checkout",
    agreed.query,
    (candidate) =>
      candidate.lifecycle === "agreed" &&
      candidate.checkout?.status === "ready" &&
      Boolean(candidate.checkout.checkout_url),
  );
}

function merchantOffers(offers) {
  return offers.map(({ definition, offer_id, configuration }) => ({
    offer_id,
    name: definition.name,
    description: definition.description,
    short_description: definition.short_description,
    cadence: definition.cadence,
    total: configuration.catalog_snapshot.reduce(
      (total, item) => total + item.unit_amount * item.quantity,
      0,
    ),
    items: configuration.catalog_snapshot.map((item) => ({
      name: item.name,
      description: item.description,
      unit_amount: item.unit_amount,
    })),
  }));
}

export async function seedDemo() {
  const workbench = await connectStripe();
  const offers = await createOffers(workbench);
  await seedCustomerStories(offers);
  await fetchJson(
    `${merchant}/api/state`,
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        ready: true,
        owner_turn_count: 1,
        offers: merchantOffers(offers),
      }),
    },
    "Merchant state",
  );
  return { offers: offers.length, seeded_haggles: 2 };
}

async function waitForServices() {
  const services = [
    ["Merchant demo", `${merchant}/health`],
    ["Demo auth", "http://127.0.0.1:8003/"],
    [
      "Control plane",
      `${controlPlane}/api/v1/public/offers/demo-startup-check`,
    ],
    ["Widget", `${widget}/demo-startup-check`],
    ["Owner desk", "http://127.0.0.1:4321/"],
  ];
  await Promise.all(
    services.map(async ([label, url]) => {
      for (let attempt = 0; attempt < 300; attempt += 1) {
        try {
          await fetch(url);
          return;
        } catch {}
        await new Promise((resolve) => setTimeout(resolve, 200));
      }
      throw new Error(`${label} did not start`);
    }),
  );
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  waitForServices()
    .then(seedDemo)
    .then((result) =>
      console.log(`
Ready for the judges.

  Customer store   http://localhost:8790
  Owner desk       http://localhost:4321
  Demo inbox       http://localhost:8790/mail
  First-run setup  http://localhost:4321/demo/scenario/setup

  ${result.offers} offers, ${result.seeded_haggles} example haggles, zero secrets.
`),
    )
    .catch((error) => {
      console.error(error);
      process.exitCode = 1;
    });
}
