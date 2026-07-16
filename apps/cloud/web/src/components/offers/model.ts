import type {
  OfferCatalogItemSnapshot,
  OfferConfiguration,
  OfferItemPolicy,
} from "@/lib/api";

const defaultTheme = {
  primary: "#315b78",
  surface: "#fffaf0",
  text: "#262421",
  muted: "#77716a",
  border: "#d8d0c4",
};

export function newItem(): {
  item: OfferCatalogItemSnapshot;
  policy: OfferItemPolicy;
} {
  const id = `itm_${crypto.randomUUID().replaceAll("-", "").slice(0, 16)}`;
  return {
    item: {
      item_id: id,
      stripe_product_id: null,
      stripe_price_id: null,
      name: "",
      description: null,
      unit_amount: 0,
      quantity: 1,
      required: true,
    },
    policy: {
      item_id: id,
      customer_can_remove: false,
      minimum_quantity: 1,
      maximum_quantity: 1,
      customer_can_suggest_unit_amount: false,
      minimum_unit_amount: 0,
      maximum_unit_amount: 0,
      unit_amount_increment: 100,
      depends_on: [],
    },
  };
}

export function newOfferConfiguration(
  merchantName: string,
): OfferConfiguration {
  const { item, policy } = newItem();
  return {
    name: "",
    merchant_display_name: merchantName,
    currency: "gbp",
    billing_mode: "subscription",
    billing_interval: "month",
    checkout: {
      mode: "stripe_hosted",
      stripe_connected_account_id: null,
      success_url: null,
      cancel_url: null,
    },
    catalog_snapshot: [item],
    policy: [policy],
    allowed_origins: [],
    terms_version: "",
    terms_url: "",
    response_expectation_hours: 24,
    theme: defaultTheme,
  };
}

export function normalizedConfiguration(
  configuration: OfferConfiguration,
): OfferConfiguration {
  return {
    ...configuration,
    name: configuration.name.trim(),
    merchant_display_name: configuration.merchant_display_name.trim(),
    currency: configuration.currency.trim().toLowerCase(),
    allowed_origins: configuration.allowed_origins
      .map((origin) => origin.trim().replace(/\/$/, ""))
      .filter(Boolean),
    terms_version: configuration.terms_version.trim(),
    terms_url: configuration.terms_url.trim(),
    checkout: {
      ...configuration.checkout,
      stripe_connected_account_id:
        configuration.checkout.stripe_connected_account_id?.trim() || null,
      success_url: configuration.checkout.success_url?.trim() || null,
      cancel_url: configuration.checkout.cancel_url?.trim() || null,
    },
    catalog_snapshot: configuration.catalog_snapshot.map((item) => ({
      ...item,
      name: item.name.trim(),
      description: item.description?.trim() || null,
      stripe_product_id: item.stripe_product_id?.trim() || null,
      stripe_price_id: item.stripe_price_id?.trim() || null,
    })),
  };
}

export function offerBlockers(configuration: OfferConfiguration): string[] {
  const blockers: string[] = [];
  if (!configuration.name.trim()) blockers.push("Name the offer");
  if (!configuration.merchant_display_name.trim())
    blockers.push("Add the customer-facing merchant name");
  if (!configuration.catalog_snapshot.length)
    blockers.push("Add at least one catalog item");
  configuration.catalog_snapshot.forEach((item, index) => {
    const policy = configuration.policy.find(
      (candidate) => candidate.item_id === item.item_id,
    );
    if (!item.name.trim()) blockers.push(`Name item ${index + 1}`);
    if (!policy) blockers.push(`Set rules for item ${index + 1}`);
    if (
      policy &&
      (policy.minimum_unit_amount > item.unit_amount ||
        policy.maximum_unit_amount < item.unit_amount)
    )
      blockers.push(
        `Keep item ${index + 1}'s baseline inside its price bounds`,
      );
    if (
      policy &&
      (policy.minimum_quantity > item.quantity ||
        policy.maximum_quantity < item.quantity)
    )
      blockers.push(
        `Keep item ${index + 1}'s baseline inside its quantity bounds`,
      );
  });
  if (!configuration.terms_version.trim()) blockers.push("Add a terms version");
  if (!configuration.terms_url.trim().startsWith("https://"))
    blockers.push("Add an HTTPS terms URL");
  return blockers;
}

export function activationBlockers(
  configuration: OfferConfiguration,
): string[] {
  const blockers = offerBlockers(configuration);
  if (!configuration.allowed_origins.length)
    blockers.push("Add at least one exact HTTPS origin");
  if (
    configuration.allowed_origins.some(
      (origin) =>
        !origin.startsWith("https://") ||
        /[/?#@\s]/.test(origin.slice("https://".length)),
    )
  )
    blockers.push("Use exact HTTPS origins without paths");
  if (configuration.checkout.mode === "stripe_hosted") {
    if (
      !configuration.checkout.stripe_connected_account_id?.startsWith("acct_")
    )
      blockers.push("Add the connected Stripe account ID");
    if (!configuration.checkout.success_url?.startsWith("https://"))
      blockers.push("Add an HTTPS Checkout success URL");
    if (!configuration.checkout.cancel_url?.startsWith("https://"))
      blockers.push("Add an HTTPS Checkout cancel URL");
    if (
      configuration.catalog_snapshot.some(
        (item) => !item.stripe_product_id?.startsWith("prod_"),
      )
    )
      blockers.push("Add a connected Stripe Product ID to every item");
    if (configuration.catalog_snapshot.some((item) => item.unit_amount <= 0))
      blockers.push("Use a positive amount for every Checkout item");
  }
  return blockers;
}

export function formatOfferMoney(amount: number, currency: string): string {
  return new Intl.NumberFormat("en-GB", {
    style: "currency",
    currency: currency.toUpperCase(),
  }).format(amount / 100);
}

export function baselineTotal(configuration: OfferConfiguration): number {
  return configuration.catalog_snapshot.reduce(
    (total, item) => total + item.unit_amount * item.quantity,
    0,
  );
}
