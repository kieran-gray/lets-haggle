import { describe, expect, it } from "vitest";
import type { StripeCatalogPrice, StripeCatalogProduct } from "@/lib/api";
import {
  baselineTotal,
  configurationWithStripePrice,
  isEligibleStripePrice,
  newOfferConfiguration,
} from "./model";

const product: StripeCatalogProduct = {
  catalog_product_id: "product_1",
  name: "Studio membership",
  description: "Monthly access to the studio.",
  active: true,
};

function price(patch: Partial<StripeCatalogPrice> = {}): StripeCatalogPrice {
  return {
    catalog_price_id: "price_1",
    catalog_product_id: product.catalog_product_id,
    active: true,
    currency: "usd",
    unit_amount: 12_500,
    price_type: "recurring",
    recurring_interval: "year",
    recurring_interval_count: 1,
    ...patch,
  };
}

describe("offer configuration", () => {
  it("derives a new offer from its first Stripe Price", () => {
    const configuration = configurationWithStripePrice(
      newOfferConfiguration("North Street Studio"),
      0,
      product,
      price(),
      "connection_1",
      true,
    );

    expect(configuration).toMatchObject({
      name: "Studio membership",
      merchant_display_name: "North Street Studio",
      currency: "usd",
      billing_mode: "subscription",
      billing_interval: "year",
      checkout: {
        mode: "stripe_hosted",
        stripe_connection_id: "connection_1",
      },
    });
    expect(configuration.catalog_snapshot[0]).toMatchObject({
      stripe_catalog_price_id: "price_1",
      name: "Studio membership",
      unit_amount: 12_500,
    });
    expect(configuration.policy[0]).toMatchObject({
      customer_can_suggest_unit_amount: false,
      minimum_unit_amount: 12_500,
      maximum_unit_amount: 12_500,
    });
  });

  it("preserves established offer details when adding another Price", () => {
    const original = {
      ...newOfferConfiguration("North Street Studio"),
      name: "Founding member package",
      currency: "gbp",
      billing_mode: "one_time" as const,
      billing_interval: null,
    };
    const configuration = configurationWithStripePrice(
      original,
      0,
      product,
      price({ price_type: "one_time", recurring_interval: null }),
      "connection_1",
      false,
    );

    expect(configuration.name).toBe("Founding member package");
    expect(configuration.currency).toBe("gbp");
    expect(configuration.billing_mode).toBe("one_time");
    expect(configuration.billing_interval).toBeNull();
  });

  it("accepts only fixed positive one-time, monthly, or yearly Prices", () => {
    expect(isEligibleStripePrice(price())).toBe(true);
    expect(
      isEligibleStripePrice(
        price({
          recurring_interval: "week",
          recurring_interval_count: 1,
        }),
      ),
    ).toBe(false);
    expect(isEligibleStripePrice(price({ unit_amount: null }))).toBe(false);
    expect(isEligibleStripePrice(price({ active: false }))).toBe(false);
  });

  it("models an add-on as an optional product with baseline quantity zero", () => {
    const configuration = newOfferConfiguration("North Street Studio");
    configuration.catalog_snapshot[0].required = false;
    configuration.catalog_snapshot[0].quantity = 0;
    configuration.policy[0].customer_can_remove = true;
    configuration.policy[0].minimum_quantity = 0;
    configuration.policy[0].maximum_quantity = 1;

    expect(baselineTotal(configuration)).toBe(0);
  });
});
