import type { OfferConfiguration } from "@/lib/api";
import ChoiceCard from "./ChoiceCard";
import Field from "./Field";
import StageHeader from "./StageHeader";
import type { ChangeConfiguration } from "./types";

export default function PaymentStage({
  configuration,
  change,
}: {
  configuration: OfferConfiguration;
  change: ChangeConfiguration;
}) {
  return (
    <>
      <StageHeader
        eyebrow="Payment"
        title="How will customers pay after an agreement?"
      />
      <div className="space-y-7 p-5 sm:p-7">
        <div className="grid gap-3 sm:grid-cols-2">
          <ChoiceCard
            selected={configuration.checkout.mode === "stripe_hosted"}
            title="Stripe Checkout"
            detail="Lets Haggle prepares Checkout from the accepted package."
            onSelect={() =>
              change({
                ...configuration,
                checkout: {
                  ...configuration.checkout,
                  mode: "stripe_hosted",
                },
              })
            }
          />
          <ChoiceCard
            selected={configuration.checkout.mode === "merchant_managed"}
            title="My payment flow"
            detail="Your server receives the sealed agreement and handles payment."
            onSelect={() =>
              change({
                ...configuration,
                checkout: {
                  ...configuration.checkout,
                  mode: "merchant_managed",
                },
              })
            }
          />
        </div>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field label="Offer name">
            <input
              className="input input-bordered bg-base-200/60 w-full"
              value={configuration.name}
              maxLength={120}
              onChange={(event) =>
                change({ ...configuration, name: event.target.value })
              }
              placeholder="Annual platform package"
            />
          </Field>
          <Field label="Merchant name">
            <input
              className="input input-bordered bg-base-200/60 w-full"
              value={configuration.merchant_display_name}
              maxLength={120}
              onChange={(event) =>
                change({
                  ...configuration,
                  merchant_display_name: event.target.value,
                })
              }
            />
          </Field>
        </div>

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
                change({ ...configuration, currency: event.target.value })
              }
            >
              <option value="gbp">GBP</option>
              <option value="usd">USD</option>
              <option value="eur">EUR</option>
            </select>
          </Field>
        </div>

        {configuration.checkout.mode === "stripe_hosted" && (
          <details className="border-base-300 border-t pt-5">
            <summary className="hover:text-primary cursor-pointer text-sm font-medium">
              Stripe connection details
            </summary>
            <div className="mt-4 max-w-md">
              <Field
                label="Connected account ID"
                info="This temporary setup field will be replaced by the connected Stripe account selector."
              >
                <input
                  className="input input-bordered bg-base-200/60 w-full font-mono text-xs"
                  value={
                    configuration.checkout.stripe_connected_account_id ?? ""
                  }
                  onChange={(event) =>
                    change({
                      ...configuration,
                      checkout: {
                        ...configuration.checkout,
                        stripe_connected_account_id: event.target.value || null,
                      },
                    })
                  }
                  placeholder="acct_..."
                />
              </Field>
            </div>
          </details>
        )}
      </div>
    </>
  );
}
