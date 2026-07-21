import type { OfferConfiguration, OfferLifecycle } from "@/lib/api";
import { formatOfferMoney } from "../model";
import StageHeader from "./StageHeader";

export default function ReviewStage({
  configuration,
  ownerTotal,
  customerFloor,
  customerCeiling,
  flexibleItems,
  readyBlockers,
  offerExists,
  lifecycle,
  dirty,
  operation,
  syncPending,
  canSave,
  installHref,
  goTo,
  save,
  activate,
  pause,
}: {
  configuration: OfferConfiguration;
  ownerTotal: number;
  customerFloor: number;
  customerCeiling: number;
  flexibleItems: number;
  readyBlockers: string[];
  offerExists: boolean;
  lifecycle: OfferLifecycle;
  dirty: boolean;
  operation: "save" | "activate" | "pause" | null;
  syncPending: boolean;
  canSave: boolean;
  installHref?: string;
  goTo: (stage: number) => void;
  save: () => Promise<void>;
  activate: () => Promise<void>;
  pause: () => Promise<void>;
}) {
  const summaries: Array<[string, string, number]> = [
    [
      "Product",
      `${configuration.catalog_snapshot.length} ${configuration.catalog_snapshot.length === 1 ? "item" : "items"}`,
      0,
    ],
    [
      "Offer details",
      configuration.checkout.mode === "stripe_hosted"
        ? "Stripe Checkout"
        : "Merchant payment flow",
      1,
    ],
    [
      "Flexibility",
      flexibleItems
        ? `${flexibleItems} flexible ${flexibleItems === 1 ? "item" : "items"}`
        : "Fixed package",
      2,
    ],
    [
      "Customer access",
      configuration.allowed_origins.filter(Boolean)[0] || "Website needed",
      3,
    ],
  ];

  return (
    <>
      <StageHeader eyebrow="Review" title="Review what customers will see" />
      <div className="space-y-6 p-5 sm:p-7">
        <section className="border-base-300 overflow-hidden border">
          <div className="grid sm:grid-cols-[minmax(0,1fr)_3.5rem_minmax(0,1fr)]">
            <div className="bg-primary/5 p-5">
              <p className="font-mono text-[10px] tracking-[0.12em] uppercase opacity-55">
                Your package
              </p>
              <p className="mt-3 font-mono text-2xl font-semibold tabular-nums">
                {formatOfferMoney(ownerTotal, configuration.currency)}
              </p>
              <div className="mt-4 space-y-2">
                {configuration.catalog_snapshot
                  .filter((item) => item.quantity > 0)
                  .map((item) => (
                    <div
                      key={item.item_id}
                      className="flex justify-between gap-4 text-xs"
                    >
                      <span>{item.name || "Unnamed item"}</span>
                      <span className="shrink-0 font-mono">
                        ×{item.quantity}
                      </span>
                    </div>
                  ))}
              </div>
              {configuration.catalog_snapshot.some(
                (item) => item.quantity === 0,
              ) && (
                <p className="text-base-content/45 mt-4 text-[10px] tracking-[0.1em] uppercase">
                  {
                    configuration.catalog_snapshot.filter(
                      (item) => item.quantity === 0,
                    ).length
                  }{" "}
                  available add-on
                  {configuration.catalog_snapshot.filter(
                    (item) => item.quantity === 0,
                  ).length === 1
                    ? ""
                    : "s"}
                </p>
              )}
            </div>
            <div className="bg-base-content text-base-100 grid grid-cols-[1fr_auto_1fr] place-items-center sm:grid-cols-1 sm:grid-rows-[1fr_auto_1fr]">
              <span className="bg-base-100/25 h-px w-full sm:h-full sm:w-px" />
              <span className="border-base-100/35 grid size-8 place-items-center rounded-full border">
                ⇄
              </span>
              <span className="bg-base-100/25 h-px w-full sm:h-full sm:w-px" />
            </div>
            <div className="bg-warning/5 p-5">
              <p className="font-mono text-[10px] tracking-[0.12em] uppercase opacity-55">
                Customer can change
              </p>
              <p className="mt-3 text-sm font-semibold">
                {flexibleItems
                  ? `${flexibleItems} package ${flexibleItems === 1 ? "item" : "items"}`
                  : "Nothing"}
              </p>
              <p className="text-base-content/55 mt-3 text-xs leading-5">
                {customerFloor === ownerTotal && customerCeiling === ownerTotal
                  ? `The package remains ${formatOfferMoney(ownerTotal, configuration.currency)}.`
                  : `Allowed range ${formatOfferMoney(customerFloor, configuration.currency)} to ${formatOfferMoney(customerCeiling, configuration.currency)}.`}
              </p>
            </div>
          </div>
        </section>

        <div className="grid gap-3 sm:grid-cols-2">
          {summaries.map(([label, value, target]) => (
            <button
              key={label}
              type="button"
              className="border-base-300 hover:border-primary/45 flex min-h-16 items-center justify-between gap-4 border px-4 text-left"
              onClick={() => goTo(target)}
            >
              <span className="min-w-0">
                <span className="text-base-content/45 block text-[10px] tracking-[0.1em] uppercase">
                  {label}
                </span>
                <span className="mt-1 block truncate text-xs font-medium">
                  {value}
                </span>
              </span>
              <span className="text-primary">Edit</span>
            </button>
          ))}
        </div>

        {readyBlockers.length > 0 ? (
          <section
            className="border-warning/30 bg-warning/8 border p-4"
            aria-live="polite"
          >
            <h3 className="text-warning text-xs font-semibold tracking-[0.1em] uppercase">
              Before activation
            </h3>
            <ul className="mt-3 space-y-2 text-xs">
              {readyBlockers.map((blocker) => (
                <li key={blocker} className="flex gap-2">
                  <span aria-hidden="true">•</span>
                  <span>{blocker}</span>
                </li>
              ))}
            </ul>
          </section>
        ) : lifecycle === "active" ? (
          <section className="border-success/30 bg-success/5 border p-4">
            <h3 className="text-success text-sm font-semibold">
              Active and ready to install
            </h3>
            <p className="text-base-content/55 mt-1 text-xs leading-5">
              Add the offer-specific button to your website, then test it from
              an approved address.
            </p>
          </section>
        ) : (
          <section className="border-success/30 bg-success/5 border p-4">
            <h3 className="text-success text-sm font-semibold">
              Ready to activate
            </h3>
          </section>
        )}

        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-end">
          {dirty && (
            <button
              type="button"
              className="btn btn-outline btn-sm"
              disabled={!canSave}
              onClick={() => void save()}
            >
              {operation === "save"
                ? "Saving…"
                : offerExists
                  ? "Save changes"
                  : "Create offer"}
            </button>
          )}
          {offerExists && lifecycle !== "active" && (
            <button
              type="button"
              className="btn btn-primary btn-sm"
              disabled={
                dirty ||
                Boolean(operation) ||
                syncPending ||
                readyBlockers.length > 0
              }
              onClick={() => void activate()}
            >
              {operation === "activate" ? "Activating…" : "Activate offer"}
            </button>
          )}
          {offerExists && lifecycle === "active" && (
            <>
              {!dirty && installHref && (
                <a href={installHref} className="btn btn-primary btn-sm">
                  Install widget
                </a>
              )}
              <button
                type="button"
                className="btn btn-ghost btn-sm text-warning"
                disabled={Boolean(operation) || syncPending}
                onClick={() => void pause()}
              >
                {operation === "pause" ? "Pausing…" : "Pause offer"}
              </button>
            </>
          )}
        </div>
      </div>
    </>
  );
}
