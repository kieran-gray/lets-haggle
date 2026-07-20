import type { OfferConfiguration } from "@/lib/api";
import Field from "./Field";
import InfoTip from "./InfoTip";
import StageHeader from "./StageHeader";
import type { ChangeConfiguration } from "./types";

export default function CustomerAccessStage({
  configuration,
  change,
}: {
  configuration: OfferConfiguration;
  change: ChangeConfiguration;
}) {
  const origins = configuration.allowed_origins.length
    ? configuration.allowed_origins
    : [""];

  const updateOrigin = (index: number, value: string) => {
    const next = [...origins];
    next[index] = value;
    change({ ...configuration, allowed_origins: next });
  };

  const removeOrigin = (index: number) =>
    change({
      ...configuration,
      allowed_origins: origins.filter(
        (_, originIndex) => originIndex !== index,
      ),
    });

  return (
    <>
      <StageHeader
        eyebrow="Customer access"
        title="Where will customers use this offer?"
      />
      <div className="space-y-6 p-5 sm:p-7">
        <div className="border-primary/20 bg-primary/5 border p-4 text-xs leading-5">
          <p className="font-semibold">Required fields are labelled.</p>
          <p className="text-base-content/55 mt-1">
            Activation requirements can be left blank while you save a draft.
          </p>
        </div>

        <fieldset>
          <legend className="sr-only">Website origins</legend>
          <div className="flex min-h-11 items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
              <span className="text-sm font-medium">Website origins</span>
              <span className="text-primary font-mono text-[9px] font-semibold tracking-[0.1em] uppercase">
                Required to activate
              </span>
            </div>
            <InfoTip label="About Website origins">
              Add every exact HTTPS site where the Lets Haggle button will
              appear. Use origins only, without paths.
            </InfoTip>
          </div>
          <div className="space-y-2">
            {origins.map((origin, index) => (
              <div key={index} className="flex items-center gap-2">
                <span className="text-base-content/40 w-6 shrink-0 text-right font-mono text-[10px] tabular-nums">
                  {String(index + 1).padStart(2, "0")}
                </span>
                <label className="sr-only" htmlFor={`website-origin-${index}`}>
                  Website origin {index + 1}
                </label>
                <input
                  id={`website-origin-${index}`}
                  type="url"
                  className="input input-bordered bg-base-200/60 min-w-0 flex-1 font-mono text-xs"
                  value={origin}
                  onChange={(event) => updateOrigin(index, event.target.value)}
                  placeholder="https://shop.example.com"
                  aria-required="true"
                />
                {origins.length > 1 && (
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm min-h-10 shrink-0"
                    onClick={() => removeOrigin(index)}
                    aria-label={`Remove website origin ${index + 1}`}
                  >
                    Remove
                  </button>
                )}
              </div>
            ))}
          </div>
          <button
            type="button"
            className="btn btn-outline btn-sm mt-3"
            disabled={origins.length >= 20}
            onClick={() =>
              change({
                ...configuration,
                allowed_origins: [...origins, ""],
              })
            }
          >
            Add another origin
          </button>
          <p className="text-base-content/45 mt-2 text-xs leading-5">
            Add production, staging, and local sites separately. Up to 20
            origins.
          </p>
        </fieldset>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field label="Terms URL" requirement="required">
            <input
              type="url"
              className="input input-bordered bg-base-200/60 w-full"
              value={configuration.terms_url}
              required
              onChange={(event) =>
                change({ ...configuration, terms_url: event.target.value })
              }
              placeholder="https://example.com/terms"
            />
          </Field>
          <Field
            label="Expected reply"
            info="Customers see this expectation while they wait. It is not a countdown."
          >
            <select
              className="select select-bordered bg-base-200/60 w-full"
              value={configuration.response_expectation_hours}
              onChange={(event) =>
                change({
                  ...configuration,
                  response_expectation_hours: Number(event.target.value),
                })
              }
            >
              <option value="4">Within a few hours</option>
              <option value="24">Within one day</option>
              <option value="48">Within two days</option>
              <option value="72">Within three days</option>
            </select>
          </Field>
        </div>

        {configuration.checkout.mode === "stripe_hosted" && (
          <section className="border-base-300 border-t pt-5">
            <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1">
              <h3 className="text-sm font-semibold">Checkout return pages</h3>
              <span className="text-primary font-mono text-[9px] font-semibold tracking-[0.1em] uppercase">
                Required to activate
              </span>
            </div>
            <p className="text-base-content/50 mt-1 text-xs leading-5">
              Stripe returns customers to these pages after Checkout.
            </p>
            <div className="mt-4 grid gap-4 sm:grid-cols-2">
              <Field label="Success URL" requirement="activation">
                <input
                  type="url"
                  className="input input-bordered bg-base-200/60 w-full text-xs"
                  value={configuration.checkout.success_url ?? ""}
                  required
                  onChange={(event) =>
                    change({
                      ...configuration,
                      checkout: {
                        ...configuration.checkout,
                        success_url: event.target.value || null,
                      },
                    })
                  }
                  placeholder="https://example.com/checkout/success"
                />
              </Field>
              <Field label="Cancel URL" requirement="activation">
                <input
                  type="url"
                  className="input input-bordered bg-base-200/60 w-full text-xs"
                  value={configuration.checkout.cancel_url ?? ""}
                  required
                  onChange={(event) =>
                    change({
                      ...configuration,
                      checkout: {
                        ...configuration.checkout,
                        cancel_url: event.target.value || null,
                      },
                    })
                  }
                  placeholder="https://example.com/checkout/cancel"
                />
              </Field>
            </div>
          </section>
        )}

        <div className="border-base-300 border-t pt-5">
          <Field
            label="Terms version"
            requirement="required"
            info="This identifies the exact terms accepted with a proposal. Change it when the linked terms change."
          >
            <input
              className="input input-bordered bg-base-200/60 w-full max-w-sm font-mono text-xs"
              value={configuration.terms_version}
              required
              onChange={(event) =>
                change({
                  ...configuration,
                  terms_version: event.target.value,
                })
              }
              placeholder="terms_2026_07"
            />
          </Field>
        </div>
      </div>
    </>
  );
}
