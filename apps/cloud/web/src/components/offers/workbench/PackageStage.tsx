import type { OfferConfiguration } from "@/lib/api";
import { formatOfferMoney } from "../model";
import Field from "./Field";
import StageHeader from "./StageHeader";
import type { UpdateItem, UpdatePolicy } from "./types";

function amountFromInput(value: string): number {
  const [whole = "0", fraction = ""] = value.replace(/[^0-9.]/g, "").split(".");
  return Number(whole || 0) * 100 + Number(fraction.padEnd(2, "0").slice(0, 2));
}

function amountForInput(value: number): string {
  return (value / 100).toFixed(2);
}

export default function PackageStage({
  configuration,
  ownerTotal,
  updateItem,
  updatePolicy,
  addItem,
  removeItem,
}: {
  configuration: OfferConfiguration;
  ownerTotal: number;
  updateItem: UpdateItem;
  updatePolicy: UpdatePolicy;
  addItem: () => void;
  removeItem: (index: number) => void;
}) {
  return (
    <>
      <StageHeader eyebrow="Package" title="What is included?" />
      <div className="space-y-5 p-5 sm:p-7">
        {configuration.catalog_snapshot.map((item, index) => {
          const policy = configuration.policy[index];
          return (
            <section
              key={item.item_id}
              className="border-base-300 bg-base-200/25 border"
            >
              <div className="border-base-300 flex items-center justify-between border-b px-4 py-3">
                <span className="font-mono text-[10px] tracking-[0.12em] uppercase opacity-50">
                  Item {index + 1}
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
                <Field label="Item name">
                  <input
                    className="input input-bordered bg-base-200/60 w-full"
                    value={item.name}
                    maxLength={160}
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
                <Field label="Baseline quantity">
                  <input
                    type="number"
                    min="1"
                    max="10000"
                    className="input input-bordered bg-base-200/60 w-full font-mono"
                    value={item.quantity}
                    onChange={(event) => {
                      const quantity = Math.max(1, Number(event.target.value));
                      updateItem(index, { quantity });
                      if (policy.minimum_quantity === policy.maximum_quantity)
                        updatePolicy(index, {
                          minimum_quantity: quantity,
                          maximum_quantity: quantity,
                        });
                    }}
                  />
                </Field>
                <Field label="Package role">
                  <select
                    className="select select-bordered bg-base-200/60 w-full"
                    value={item.required ? "required" : "optional"}
                    onChange={(event) => {
                      const required = event.target.value === "required";
                      updateItem(index, { required });
                      if (required)
                        updatePolicy(index, {
                          customer_can_remove: false,
                          minimum_quantity: Math.max(
                            1,
                            policy.minimum_quantity,
                          ),
                        });
                    }}
                  >
                    <option value="required">Required</option>
                    <option value="optional">Optional</option>
                  </select>
                </Field>
              </div>
              <details className="border-base-300 border-t px-4 py-3">
                <summary className="hover:text-primary cursor-pointer text-xs font-medium">
                  Stripe product references
                </summary>
                <div className="mt-4 grid gap-4 sm:grid-cols-2">
                  <Field label="Product ID">
                    <input
                      className="input input-bordered bg-base-200/60 w-full font-mono text-xs"
                      value={item.stripe_product_id ?? ""}
                      onChange={(event) =>
                        updateItem(index, {
                          stripe_product_id: event.target.value || null,
                        })
                      }
                      placeholder="prod_..."
                    />
                  </Field>
                  <Field label="Price ID">
                    <input
                      className="input input-bordered bg-base-200/60 w-full font-mono text-xs"
                      value={item.stripe_price_id ?? ""}
                      onChange={(event) =>
                        updateItem(index, {
                          stripe_price_id: event.target.value || null,
                        })
                      }
                      placeholder="price_..."
                    />
                  </Field>
                </div>
              </details>
            </section>
          );
        })}
        <button
          type="button"
          className="btn btn-outline btn-sm"
          onClick={addItem}
        >
          Add item
        </button>
        <div className="bg-base-content text-base-100 flex items-end justify-between gap-4 p-4">
          <span className="font-mono text-[10px] tracking-[0.14em] uppercase opacity-65">
            Baseline total
          </span>
          <strong className="font-mono text-xl tabular-nums">
            {formatOfferMoney(ownerTotal, configuration.currency)}
          </strong>
        </div>
      </div>
    </>
  );
}
