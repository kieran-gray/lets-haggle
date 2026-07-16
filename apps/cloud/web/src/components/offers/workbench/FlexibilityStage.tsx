import type { OfferConfiguration } from "@/lib/api";
import { formatOfferMoney } from "../model";
import Field from "./Field";
import InfoTip from "./InfoTip";
import StageHeader from "./StageHeader";
import type { UpdatePolicy } from "./types";

function amountFromInput(value: string): number {
  const [whole = "0", fraction = ""] = value.replace(/[^0-9.]/g, "").split(".");
  return Number(whole || 0) * 100 + Number(fraction.padEnd(2, "0").slice(0, 2));
}

function amountForInput(value: number): string {
  return (value / 100).toFixed(2);
}

export default function FlexibilityStage({
  configuration,
  updatePolicy,
}: {
  configuration: OfferConfiguration;
  updatePolicy: UpdatePolicy;
}) {
  return (
    <>
      <StageHeader eyebrow="Flexibility" title="What can customers change?" />
      <div className="space-y-5 p-5 sm:p-7">
        {configuration.catalog_snapshot.map((item, index) => {
          const policy = configuration.policy[index];
          const quantityFlexible =
            policy.minimum_quantity !== policy.maximum_quantity;
          return (
            <section key={item.item_id} className="border-base-300 border">
              <div className="border-base-300 flex flex-wrap items-center justify-between gap-3 border-b px-4 py-3">
                <div>
                  <h3 className="text-sm font-semibold">
                    {item.name || `Item ${index + 1}`}
                  </h3>
                  <p className="text-base-content/45 mt-1 text-xs">
                    {item.required ? "Required" : "Optional"} ·{" "}
                    {formatOfferMoney(item.unit_amount, configuration.currency)}{" "}
                    each
                  </p>
                </div>
                <span className="font-mono text-xs tabular-nums">
                  ×{item.quantity}
                </span>
              </div>
              <div className="space-y-4 p-4">
                <label className="flex min-h-11 items-center justify-between gap-4 text-sm">
                  <span>Remove this item</span>
                  <input
                    type="checkbox"
                    className="toggle toggle-sm toggle-primary"
                    disabled={item.required}
                    checked={policy.customer_can_remove}
                    onChange={(event) =>
                      updatePolicy(index, {
                        customer_can_remove: event.target.checked,
                        minimum_quantity: event.target.checked
                          ? 0
                          : Math.max(1, policy.minimum_quantity),
                      })
                    }
                  />
                </label>
                <label className="flex min-h-11 items-center justify-between gap-4 text-sm">
                  <span>Change quantity</span>
                  <input
                    type="checkbox"
                    className="toggle toggle-sm toggle-primary"
                    checked={quantityFlexible}
                    onChange={(event) =>
                      updatePolicy(
                        index,
                        event.target.checked
                          ? {
                              minimum_quantity: item.required
                                ? 1
                                : policy.customer_can_remove
                                  ? 0
                                  : 1,
                              maximum_quantity: Math.max(
                                item.quantity + 1,
                                item.quantity * 3,
                              ),
                            }
                          : {
                              minimum_quantity: policy.customer_can_remove
                                ? 0
                                : item.quantity,
                              maximum_quantity: item.quantity,
                            },
                      )
                    }
                  />
                </label>
                <label className="flex min-h-11 items-center justify-between gap-4 text-sm">
                  <span>Suggest a price</span>
                  <input
                    type="checkbox"
                    className="toggle toggle-sm toggle-primary"
                    checked={policy.customer_can_suggest_unit_amount}
                    onChange={(event) => {
                      const enabled = event.target.checked;
                      updatePolicy(index, {
                        customer_can_suggest_unit_amount: enabled,
                        minimum_unit_amount: enabled
                          ? Math.floor(item.unit_amount * 0.8)
                          : item.unit_amount,
                        maximum_unit_amount: item.unit_amount,
                      });
                    }}
                  />
                </label>

                {(quantityFlexible ||
                  policy.customer_can_suggest_unit_amount) && (
                  <div className="border-warning/25 bg-warning/8 mt-2 border p-4">
                    <div className="mb-3 flex items-center gap-1">
                      <h4 className="text-warning text-xs font-semibold tracking-[0.1em] uppercase">
                        Your limits
                      </h4>
                      <InfoTip label="About private limits">
                        Customers can submit proposals against these limits, but
                        they cannot see the limits themselves.
                      </InfoTip>
                    </div>
                    <div className="grid gap-4 sm:grid-cols-2">
                      {quantityFlexible && (
                        <>
                          <Field label="Minimum quantity">
                            <input
                              type="number"
                              min={item.required ? 1 : 0}
                              max="10000"
                              className="input input-bordered bg-base-100 w-full font-mono"
                              value={policy.minimum_quantity}
                              onChange={(event) =>
                                updatePolicy(index, {
                                  minimum_quantity: Number(event.target.value),
                                })
                              }
                            />
                          </Field>
                          <Field label="Maximum quantity">
                            <input
                              type="number"
                              min="1"
                              max="10000"
                              className="input input-bordered bg-base-100 w-full font-mono"
                              value={policy.maximum_quantity}
                              onChange={(event) =>
                                updatePolicy(index, {
                                  maximum_quantity: Number(event.target.value),
                                })
                              }
                            />
                          </Field>
                        </>
                      )}
                      {policy.customer_can_suggest_unit_amount && (
                        <>
                          <Field label="Minimum unit price">
                            <input
                              className="input input-bordered bg-base-100 w-full font-mono tabular-nums"
                              inputMode="decimal"
                              value={amountForInput(policy.minimum_unit_amount)}
                              onChange={(event) =>
                                updatePolicy(index, {
                                  minimum_unit_amount: amountFromInput(
                                    event.target.value,
                                  ),
                                })
                              }
                            />
                          </Field>
                          <Field label="Maximum unit price">
                            <input
                              className="input input-bordered bg-base-100 w-full font-mono tabular-nums"
                              inputMode="decimal"
                              value={amountForInput(policy.maximum_unit_amount)}
                              onChange={(event) =>
                                updatePolicy(index, {
                                  maximum_unit_amount: amountFromInput(
                                    event.target.value,
                                  ),
                                })
                              }
                            />
                          </Field>
                        </>
                      )}
                    </div>
                  </div>
                )}
              </div>
            </section>
          );
        })}
      </div>
    </>
  );
}
