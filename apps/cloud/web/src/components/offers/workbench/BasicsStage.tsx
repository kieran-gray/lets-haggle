import type { OfferConfiguration, StripeConnection } from "@/lib/api";
import { routes } from "@/lib/routes";
import ChoiceCard from "./ChoiceCard";
import Field from "./Field";
import StageHeader from "./StageHeader";
import type { ChangeConfiguration } from "./types";

export default function BasicsStage({
  configuration,
  stripeConnection,
  change,
  goToProduct,
}: {
  configuration: OfferConfiguration;
  stripeConnection?: StripeConnection;
  change: ChangeConfiguration;
  goToProduct: () => void;
}) {
  const hasStripeSelection = configuration.catalog_snapshot.some(
    (item) => item.stripe_catalog_price_id,
  );
  const billingLabel =
    configuration.billing_mode === "one_time"
      ? "One time"
      : `Every ${configuration.billing_interval ?? "term"}`;

  const useStripeCheckout = () => {
    if (configuration.checkout.mode !== "stripe_hosted") {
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
    }
    if (!hasStripeSelection) goToProduct();
  };

  const useMerchantPaymentFlow = () =>
    change({
      ...configuration,
      checkout: {
        ...configuration.checkout,
        mode: "merchant_managed",
        stripe_connection_id: null,
        stripe_connected_account_id: null,
      },
      catalog_snapshot: clearStripeSelections(configuration),
    });

  return (
    <>
      <StageHeader
        eyebrow="Offer details"
        title="Confirm how this offer will appear"
      />
      <div className="space-y-7 p-5 sm:p-7">
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label="Offer name" requirement="required">
            <input
              className="input input-bordered bg-base-200/60 w-full"
              value={configuration.name}
              maxLength={120}
              required
              onChange={(event) =>
                change({ ...configuration, name: event.target.value })
              }
              placeholder="Annual platform package"
            />
          </Field>
          <Field
            label="Merchant name"
            requirement="required"
            info="Customers see this name throughout the negotiation. It is filled from your Organisation, but you can change it for this offer."
          >
            <input
              className="input input-bordered bg-base-200/60 w-full"
              value={configuration.merchant_display_name}
              maxLength={120}
              required
              onChange={(event) =>
                change({
                  ...configuration,
                  merchant_display_name: event.target.value,
                })
              }
            />
          </Field>
        </div>

        {configuration.checkout.mode === "stripe_hosted" &&
        hasStripeSelection ? (
          <section className="border-base-300 bg-base-200/25 border p-4">
            <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
              <div>
                <p className="text-sm font-semibold">
                  Billing follows the selected Stripe Price
                </p>
                <p className="text-base-content/50 mt-1 text-xs">
                  Change the Product or Price to update these details.
                </p>
              </div>
              <button
                type="button"
                className="btn btn-ghost btn-sm min-h-10 shrink-0"
                onClick={goToProduct}
              >
                Change Product
              </button>
            </div>
            <dl className="border-base-300 bg-base-300 mt-4 grid gap-px border sm:grid-cols-2">
              <div className="bg-base-100 p-3">
                <dt className="text-base-content/45 font-mono text-[10px] tracking-[0.1em] uppercase">
                  Billing
                </dt>
                <dd className="mt-1 text-sm font-semibold">{billingLabel}</dd>
              </div>
              <div className="bg-base-100 p-3">
                <dt className="text-base-content/45 font-mono text-[10px] tracking-[0.1em] uppercase">
                  Currency
                </dt>
                <dd className="mt-1 font-mono text-sm font-semibold">
                  {configuration.currency.toUpperCase()}
                </dd>
              </div>
            </dl>
          </section>
        ) : (
          <div className="grid gap-4 sm:grid-cols-3">
            <Field label="Billing">
              <select
                className="select select-bordered bg-base-200/60 w-full"
                value={configuration.billing_mode}
                onChange={(event) => {
                  const mode = event.target
                    .value as OfferConfiguration["billing_mode"];
                  change({
                    ...configuration,
                    billing_mode: mode,
                    billing_interval: mode === "one_time" ? null : "month",
                    catalog_snapshot: clearStripeSelections(configuration),
                  });
                }}
              >
                <option value="subscription">Recurring</option>
                <option value="one_time">One time</option>
              </select>
            </Field>
            {configuration.billing_mode === "subscription" && (
              <Field label="Schedule">
                <select
                  className="select select-bordered bg-base-200/60 w-full"
                  value={configuration.billing_interval ?? "month"}
                  onChange={(event) =>
                    change({
                      ...configuration,
                      billing_interval: event.target.value as "month" | "year",
                      catalog_snapshot: clearStripeSelections(configuration),
                    })
                  }
                >
                  <option value="month">Monthly</option>
                  <option value="year">Yearly</option>
                </select>
              </Field>
            )}
            <Field label="Currency">
              <select
                className="select select-bordered bg-base-200/60 w-full"
                value={configuration.currency}
                onChange={(event) =>
                  change({
                    ...configuration,
                    currency: event.target.value,
                    catalog_snapshot: clearStripeSelections(configuration),
                  })
                }
              >
                {!["gbp", "usd", "eur"].includes(configuration.currency) && (
                  <option value={configuration.currency}>
                    {configuration.currency.toUpperCase()}
                  </option>
                )}
                <option value="gbp">GBP</option>
                <option value="usd">USD</option>
                <option value="eur">EUR</option>
              </select>
            </Field>
          </div>
        )}

        <div className="grid gap-3 sm:grid-cols-2">
          <ChoiceCard
            selected={configuration.checkout.mode === "stripe_hosted"}
            title="Stripe Checkout"
            detail="Lets Haggle prepares Checkout from the accepted package."
            onSelect={useStripeCheckout}
          />
          <ChoiceCard
            selected={configuration.checkout.mode === "merchant_managed"}
            title="My payment flow"
            detail="Your server receives the sealed agreement and handles payment."
            onSelect={useMerchantPaymentFlow}
          />
        </div>

        {configuration.checkout.mode === "stripe_hosted" && (
          <section className="border-base-300 bg-base-200/25 flex flex-col gap-3 border p-4 sm:flex-row sm:items-center sm:justify-between">
            <div className="flex min-w-0 items-center gap-3">
              <span
                className={`size-2.5 shrink-0 rounded-full ${
                  stripeConnection?.state === "active"
                    ? "bg-success"
                    : "bg-error"
                }`}
                aria-hidden="true"
              />
              <div className="min-w-0">
                <p className="text-sm font-semibold">
                  {stripeConnection?.state === "active"
                    ? (stripeConnection.display_name ?? "Stripe connected")
                    : "Stripe needs attention"}
                </p>
                <p className="text-base-content/50 mt-0.5 text-xs">
                  {stripeConnection?.state === "active"
                    ? `${stripeConnection.environment === "live" ? "Live" : "Sandbox"} catalog available to this offer`
                    : "Reconnect before using Stripe Checkout"}
                </p>
              </div>
            </div>
            <a
              href={routes.stripeSettings}
              className="btn btn-ghost btn-sm min-h-10 shrink-0"
            >
              Manage in Settings
            </a>
          </section>
        )}
      </div>
    </>
  );
}

function clearStripeSelections(configuration: OfferConfiguration) {
  return configuration.catalog_snapshot.map((item) => ({
    ...item,
    stripe_catalog_price_id: null,
    stripe_product_id: null,
    stripe_price_id: null,
  }));
}
