import type {
  OfferConfiguration,
  StripeCatalog,
  StripeCatalogPrice,
  StripeConnection,
} from "@/lib/api";
import { formatOfferMoney, isEligibleStripePrice } from "../model";
import Field from "./Field";
import StageHeader from "./StageHeader";
import type {
  ChangeConfiguration,
  SelectStripePrice,
  UpdateItem,
  UpdatePolicy,
} from "./types";

function amountFromInput(value: string): number {
  const [whole = "0", fraction = ""] = value.replace(/[^0-9.]/g, "").split(".");
  return Number(whole || 0) * 100 + Number(fraction.padEnd(2, "0").slice(0, 2));
}

function amountForInput(value: number): string {
  return (value / 100).toFixed(2);
}

export default function PackageStage({
  configuration,
  stripeConnection,
  stripeCatalog,
  ownerTotal,
  change,
  updateItem,
  updatePolicy,
  selectStripePrice,
  addItem,
  removeItem,
}: {
  configuration: OfferConfiguration;
  stripeConnection?: StripeConnection;
  stripeCatalog?: StripeCatalog;
  ownerTotal: number;
  change: ChangeConfiguration;
  updateItem: UpdateItem;
  updatePolicy: UpdatePolicy;
  selectStripePrice: SelectStripePrice;
  addItem: () => void;
  removeItem: (index: number) => void;
}) {
  const hasStripeSelection = configuration.catalog_snapshot.some(
    (item) => item.stripe_catalog_price_id,
  );
  const usesStripe = configuration.checkout.mode === "stripe_hosted";

  const useMerchantPaymentFlow = () =>
    change({
      ...configuration,
      checkout: {
        ...configuration.checkout,
        mode: "merchant_managed",
        stripe_connection_id: null,
        stripe_connected_account_id: null,
      },
      catalog_snapshot: configuration.catalog_snapshot.map((item) => ({
        ...item,
        stripe_catalog_price_id: null,
        stripe_product_id: null,
        stripe_price_id: null,
      })),
    });

  const useStripeCatalog = () =>
    change({
      ...configuration,
      checkout: {
        ...configuration.checkout,
        mode: "stripe_hosted",
        stripe_connection_id:
          configuration.checkout.stripe_connection_id ??
          stripeConnection?.stripe_connection_id ??
          null,
      },
    });

  return (
    <>
      <StageHeader
        eyebrow="Product"
        title={
          usesStripe && !hasStripeSelection
            ? "Choose what customers can negotiate"
            : "Build the starting package"
        }
      />
      <div className="space-y-5 p-5 sm:p-7">
        <section className="border-base-300 bg-base-200/25 flex flex-col gap-4 border p-4 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <p className="text-sm font-semibold">
              {usesStripe
                ? (stripeConnection?.display_name ?? "Your Stripe catalog")
                : "Your own payment flow"}
            </p>
            <p className="text-base-content/55 mt-1 max-w-xl text-xs leading-5">
              {usesStripe
                ? "Choose an imported Price. Its Product, amount, currency, and billing schedule become the starting offer."
                : "Enter the package and amount here. Your server will receive the sealed agreement and handle payment."}
            </p>
          </div>
          <button
            type="button"
            className="btn btn-ghost btn-sm min-h-10 shrink-0"
            onClick={usesStripe ? useMerchantPaymentFlow : useStripeCatalog}
          >
            {usesStripe ? "Use my payment flow" : "Use Stripe catalog"}
          </button>
        </section>

        {configuration.catalog_snapshot.map((item, index) => {
          const policy = configuration.policy[index];
          return (
            <section
              key={item.item_id}
              className="border-base-300 bg-base-200/25 border"
            >
              <div className="border-base-300 flex items-center justify-between border-b px-4 py-3">
                <span className="font-mono text-[10px] tracking-[0.12em] uppercase opacity-50">
                  {index === 0
                    ? "Starting product"
                    : `Additional product ${index + 1}`}
                </span>
                {configuration.catalog_snapshot.length > 1 && (
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm text-error"
                    onClick={() => removeItem(index)}
                  >
                    Remove
                  </button>
                )}
              </div>
              <div className="grid gap-4 p-4 sm:grid-cols-2">
                {configuration.checkout.mode === "stripe_hosted" ? (
                  <StripeCatalogSelection
                    configuration={configuration}
                    connection={stripeConnection}
                    catalog={stripeCatalog}
                    selectedCatalogPriceId={item.stripe_catalog_price_id}
                    deriveOfferDetails={!hasStripeSelection}
                    clearSelection={() =>
                      updateItem(index, {
                        stripe_catalog_price_id: null,
                        stripe_product_id: null,
                        stripe_price_id: null,
                      })
                    }
                    selectPrice={(product, price) =>
                      selectStripePrice(index, product, price)
                    }
                  />
                ) : (
                  <>
                    <Field label="Item name" requirement="required">
                      <input
                        className="input input-bordered bg-base-200/60 w-full"
                        value={item.name}
                        maxLength={160}
                        required
                        onChange={(event) =>
                          updateItem(index, { name: event.target.value })
                        }
                        placeholder="Platform access"
                      />
                    </Field>
                    <Field label="Unit price">
                      <input
                        className="input input-bordered bg-base-200/60 w-full font-mono tabular-nums"
                        inputMode="decimal"
                        value={amountForInput(item.unit_amount)}
                        onChange={(event) => {
                          const amount = amountFromInput(event.target.value);
                          updateItem(index, { unit_amount: amount });
                          if (!policy.customer_can_suggest_unit_amount)
                            updatePolicy(index, {
                              minimum_unit_amount: amount,
                              maximum_unit_amount: amount,
                            });
                        }}
                      />
                    </Field>
                  </>
                )}
                <Field
                  label="Baseline quantity"
                  info="Use 0 for an optional add-on. Customers can choose it from the complete product list."
                >
                  <input
                    type="number"
                    min={item.required ? 1 : 0}
                    max="10000"
                    className="input input-bordered bg-base-200/60 w-full font-mono"
                    value={item.quantity}
                    onChange={(event) => {
                      const quantity = Math.max(
                        item.required ? 1 : 0,
                        Number(event.target.value) || 0,
                      );
                      const fixedIncludedQuantity =
                        Math.max(1, policy.minimum_quantity) ===
                        policy.maximum_quantity;
                      updateItem(index, { quantity });
                      if (quantity === 0)
                        updatePolicy(index, {
                          customer_can_remove: true,
                          minimum_quantity: 0,
                          maximum_quantity: fixedIncludedQuantity
                            ? 1
                            : Math.max(1, policy.maximum_quantity),
                        });
                      else if (fixedIncludedQuantity)
                        updatePolicy(index, {
                          minimum_quantity: quantity,
                          maximum_quantity: quantity,
                        });
                    }}
                  />
                </Field>
                <Field label="Product role">
                  <select
                    className="select select-bordered bg-base-200/60 w-full"
                    value={item.required ? "required" : "optional"}
                    onChange={(event) => {
                      const required = event.target.value === "required";
                      if (required) {
                        const quantity = Math.max(1, item.quantity);
                        updateItem(index, {
                          required: true,
                          quantity,
                        });
                        updatePolicy(index, {
                          customer_can_remove: false,
                          minimum_quantity: Math.max(
                            1,
                            policy.minimum_quantity,
                          ),
                          maximum_quantity: Math.max(
                            quantity,
                            policy.maximum_quantity,
                          ),
                        });
                        return;
                      }
                      updateItem(index, {
                        required: false,
                      });
                      updatePolicy(index, {
                        customer_can_remove: true,
                        minimum_quantity:
                          item.quantity === 0 ? 0 : policy.minimum_quantity,
                        maximum_quantity: Math.max(1, policy.maximum_quantity),
                      });
                    }}
                  >
                    <option value="required">Required in every proposal</option>
                    <option value="optional">Optional product</option>
                  </select>
                </Field>
              </div>
            </section>
          );
        })}
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          {(!usesStripe || hasStripeSelection) && (
            <button
              type="button"
              className="btn btn-outline btn-sm"
              onClick={addItem}
            >
              Add another product
            </button>
          )}
          <div className="bg-base-content text-base-100 flex flex-1 items-end justify-between gap-4 p-4 sm:ml-auto sm:max-w-sm">
            <span className="font-mono text-[10px] tracking-[0.14em] uppercase opacity-65">
              Starting total
            </span>
            <strong className="font-mono text-xl tabular-nums">
              {usesStripe && !hasStripeSelection
                ? "Choose a Price"
                : formatOfferMoney(ownerTotal, configuration.currency)}
            </strong>
          </div>
        </div>
      </div>
    </>
  );
}

function StripeCatalogSelection({
  configuration,
  connection,
  catalog,
  selectedCatalogPriceId,
  deriveOfferDetails,
  clearSelection,
  selectPrice,
}: {
  configuration: OfferConfiguration;
  connection?: StripeConnection;
  catalog?: StripeCatalog;
  selectedCatalogPriceId: string | null;
  deriveOfferDetails: boolean;
  clearSelection: () => void;
  selectPrice: (
    product: NonNullable<StripeCatalog["products"][number]>,
    price: StripeCatalogPrice,
  ) => void;
}) {
  const products = new Map(
    catalog?.products.map((product) => [product.catalog_product_id, product]) ??
      [],
  );
  const prices =
    catalog?.prices.filter((price) => {
      const product = products.get(price.catalog_product_id);
      return (
        product?.active &&
        isEligibleStripePrice(price) &&
        (deriveOfferDetails ||
          (price.currency === configuration.currency &&
            priceMatchesBilling(price, configuration)))
      );
    }) ?? [];
  const selectedPrice = catalog?.prices.find(
    (price) => price.catalog_price_id === selectedCatalogPriceId,
  );
  const selectedProduct = selectedPrice
    ? products.get(selectedPrice.catalog_product_id)
    : undefined;
  const selectionIsEligible = prices.some(
    (price) => price.catalog_price_id === selectedCatalogPriceId,
  );

  return (
    <div className="border-base-300 bg-base-100 grid gap-3 border p-3 sm:col-span-2 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end">
      <Field label="Stripe Product and Price" requirement="required">
        <select
          className="select select-bordered bg-base-200/60 w-full"
          value={selectedCatalogPriceId ?? ""}
          disabled={!connection || !catalog || !prices.length}
          required
          onChange={(event) => {
            const price = prices.find(
              (candidate) => candidate.catalog_price_id === event.target.value,
            );
            const product = price
              ? products.get(price.catalog_product_id)
              : undefined;
            if (!price || !product || price.unit_amount === null) {
              clearSelection();
              return;
            }
            selectPrice(product, price);
          }}
        >
          <option value="">
            {!connection
              ? "Reconnect Stripe in Settings first"
              : !catalog
                ? "Refresh the Stripe catalog first"
                : prices.length
                  ? "Choose a Product and Price"
                  : deriveOfferDetails
                    ? "No active fixed Prices are available"
                    : "No Prices match this offer"}
          </option>
          {selectedCatalogPriceId && !selectionIsEligible && (
            <option value={selectedCatalogPriceId} disabled>
              Selected Price is no longer available
            </option>
          )}
          {prices.map((price) => {
            const product = products.get(price.catalog_product_id);
            return (
              <option
                key={price.catalog_price_id}
                value={price.catalog_price_id}
              >
                {product?.name ?? "Stripe Product"} ·{" "}
                {formatOfferMoney(price.unit_amount ?? 0, price.currency)}
                {priceCadence(price)}
              </option>
            );
          })}
        </select>
      </Field>
      <div className="min-w-40 sm:text-right">
        <span className="text-base-content/40 block font-mono text-[10px] tracking-[0.1em] uppercase">
          Imported amount
        </span>
        <strong className="mt-1 block font-mono text-sm tabular-nums">
          {selectedPrice?.unit_amount != null
            ? formatOfferMoney(
                selectedPrice.unit_amount,
                selectedPrice.currency,
              )
            : "Not selected"}
        </strong>
      </div>
      {selectedProduct?.description && (
        <p className="text-base-content/50 text-xs leading-5 sm:col-span-2">
          {selectedProduct.description}
        </p>
      )}
      {selectedPrice && selectionIsEligible && (
        <p className="text-primary text-xs leading-5 sm:col-span-2">
          Currency, billing schedule, and list amount follow this Stripe Price.
        </p>
      )}
      {catalog?.state === "syncing" && (
        <p className="text-primary text-xs leading-5 sm:col-span-2">
          Stripe is refreshing. This is the last complete catalog snapshot.
        </p>
      )}
      {catalog?.state === "attention" && (
        <p className="text-error text-xs leading-5 sm:col-span-2">
          This is the last complete snapshot. Refresh Stripe before publishing
          changes.
        </p>
      )}
    </div>
  );
}

function priceMatchesBilling(
  price: StripeCatalogPrice,
  configuration: OfferConfiguration,
) {
  if (configuration.billing_mode === "one_time") {
    return price.price_type === "one_time";
  }
  return (
    price.price_type === "recurring" &&
    price.recurring_interval === configuration.billing_interval &&
    price.recurring_interval_count === 1
  );
}

function priceCadence(price: StripeCatalogPrice) {
  if (price.price_type !== "recurring" || !price.recurring_interval) return "";
  return ` / ${price.recurring_interval}`;
}
