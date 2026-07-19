import assert from "node:assert/strict";
import test from "node:test";

import {
  merchantOffers,
  offerConfiguration,
  programmeDefinitions,
} from "./seed.mjs";

function catalogue() {
  const selections = programmeDefinitions.flatMap(
    (definition) => definition.selections,
  );
  const unique = [
    ...new Map(
      selections.map((selection) => [selection.product, selection]),
    ).values(),
  ];
  return {
    products: unique.map((selection, index) => ({
      catalog_product_id: `product_${index}`,
      name: selection.product,
      description: `${selection.product} description`,
    })),
    prices: unique.map((selection, index) => ({
      catalog_price_id: `price_${index}`,
      catalog_product_id: `product_${index}`,
      price_type: "one_time",
      unit_amount: selection.amount,
    })),
  };
}

const connection = {
  stripe_connection_id: "connection_1",
  stripe_account_id: "account_1",
};

test("lower-tier offers expose zero-baseline optional add-ons", () => {
  const catalog = catalogue();
  for (const definition of programmeDefinitions.slice(0, 2)) {
    const configuration = offerConfiguration(definition, connection, catalog);
    const addOns = configuration.catalog_snapshot.filter(
      (item) => !item.required,
    );

    assert.equal(addOns.length, 2);
    for (const addOn of addOns) {
      const policy = configuration.policy.find(
        (candidate) => candidate.item_id === addOn.item_id,
      );
      assert.equal(addOn.quantity, 0);
      assert.equal(policy.minimum_quantity, 0);
      assert.equal(policy.maximum_quantity, 1);
      assert.equal(policy.customer_can_remove, true);
    }
  }
});

test("merchant totals exclude add-ons while keeping them visible", () => {
  const catalog = catalogue();
  const offers = programmeDefinitions.map((definition, index) => ({
    definition,
    offer_id: `offer_${index}`,
    configuration: offerConfiguration(definition, connection, catalog),
  }));
  const merchant = merchantOffers(offers);

  assert.deepEqual(
    merchant.map((offer) => offer.total),
    [480_000, 840_000, 1_000_000],
  );
  assert.deepEqual(
    merchant.map((offer) =>
      offer.items.filter((item) => !item.required).map((item) => item.quantity),
    ),
    [[0, 0], [0, 0], [0]],
  );
});
