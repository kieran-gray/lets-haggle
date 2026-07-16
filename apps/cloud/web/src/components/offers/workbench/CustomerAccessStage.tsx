import type { OfferConfiguration } from "@/lib/api";
import Field from "./Field";
import StageHeader from "./StageHeader";
import type { ChangeConfiguration } from "./types";

export default function CustomerAccessStage({
  configuration,
  change,
}: {
  configuration: OfferConfiguration;
  change: ChangeConfiguration;
}) {
  return (
    <>
      <StageHeader
        eyebrow="Customer access"
        title="Where will customers use this offer?"
      />
      <div className="space-y-6 p-5 sm:p-7">
        <Field
          label="Website origin"
          info="Use the exact HTTPS site where the Lets Haggle button will appear. Paths are not included."
        >
          <textarea
            className="textarea textarea-bordered bg-base-200/60 min-h-20 w-full font-mono text-xs"
            value={configuration.allowed_origins.join("\n")}
            onChange={(event) =>
              change({
                ...configuration,
                allowed_origins: event.target.value.split("\n"),
              })
            }
            placeholder="https://shop.example.com"
          />
        </Field>
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label="Terms URL">
            <input
              type="url"
              className="input input-bordered bg-base-200/60 w-full"
              value={configuration.terms_url}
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
          <details className="border-base-300 border-t pt-5">
            <summary className="hover:text-primary cursor-pointer text-sm font-medium">
              Checkout return pages
            </summary>
            <div className="mt-4 grid gap-4 sm:grid-cols-2">
              <Field label="Success URL">
                <input
                  type="url"
                  className="input input-bordered bg-base-200/60 w-full text-xs"
                  value={configuration.checkout.success_url ?? ""}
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
              <Field label="Cancel URL">
                <input
                  type="url"
                  className="input input-bordered bg-base-200/60 w-full text-xs"
                  value={configuration.checkout.cancel_url ?? ""}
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
          </details>
        )}

        <details className="border-base-300 border-t pt-5">
          <summary className="hover:text-primary cursor-pointer text-sm font-medium">
            Advanced
          </summary>
          <div className="mt-4 space-y-5">
            <Field
              label="Terms version"
              info="This identifies the exact terms accepted with a proposal. Change it when the linked terms change."
            >
              <input
                className="input input-bordered bg-base-200/60 w-full max-w-sm font-mono text-xs"
                value={configuration.terms_version}
                onChange={(event) =>
                  change({
                    ...configuration,
                    terms_version: event.target.value,
                  })
                }
                placeholder="terms_2026_07"
              />
            </Field>
            <details>
              <summary className="hover:text-primary cursor-pointer text-xs">
                Customize appearance
              </summary>
              <div className="mt-4 grid gap-4 sm:grid-cols-2">
                {(
                  Object.keys(configuration.theme) as Array<
                    keyof OfferConfiguration["theme"]
                  >
                ).map((token) => (
                  <Field key={token} label={token.replace("_", " ")}>
                    <div className="join w-full">
                      <input
                        type="color"
                        className="join-item h-10 w-12 cursor-pointer border p-0"
                        value={configuration.theme[token]}
                        onChange={(event) =>
                          change({
                            ...configuration,
                            theme: {
                              ...configuration.theme,
                              [token]: event.target.value,
                            },
                          })
                        }
                      />
                      <input
                        className="input input-bordered join-item min-w-0 flex-1 font-mono text-xs"
                        value={configuration.theme[token]}
                        onChange={(event) =>
                          change({
                            ...configuration,
                            theme: {
                              ...configuration.theme,
                              [token]: event.target.value,
                            },
                          })
                        }
                      />
                    </div>
                  </Field>
                ))}
              </div>
            </details>
          </div>
        </details>
      </div>
    </>
  );
}
