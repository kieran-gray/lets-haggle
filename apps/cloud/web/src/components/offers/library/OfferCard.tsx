import type { Offer, OfferLifecycle } from "@/lib/api";
import { routes } from "@/lib/routes";
import { formatOfferMoney } from "../model";

const statusTone: Record<OfferLifecycle, string> = {
  draft: "border-base-300 bg-base-200 text-base-content/60",
  active: "border-success/30 bg-success/10 text-success",
  paused: "border-warning/30 bg-warning/10 text-warning",
};

export default function OfferCard({ offer }: { offer: Offer }) {
  const config = offer.configuration;
  const cadence =
    config.billing_mode === "one_time"
      ? "one time"
      : `per ${config.billing_interval ?? "term"}`;
  const nextAction =
    offer.lifecycle === "draft"
      ? "Continue setup"
      : offer.lifecycle === "paused"
        ? "Review offer"
        : "View offer";

  return (
    <a
      href={routes.offer(offer.offer_id)}
      className="border-base-300 bg-base-100 hover:border-primary/50 group grid gap-5 border p-5 transition-[border-color,transform] duration-150 active:scale-[0.995] sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center"
    >
      <div className="min-w-0">
        <div className="flex flex-wrap items-center gap-3">
          <h2 className="truncate text-sm font-semibold">{config.name}</h2>
          <span
            className={`rounded-field border px-2 py-1 text-[10px] font-semibold tracking-[0.12em] uppercase ${statusTone[offer.lifecycle]}`}
          >
            {offer.lifecycle}
          </span>
        </div>
        <p className="text-base-content/50 mt-2 text-xs">
          {config.catalog_snapshot.length}{" "}
          {config.catalog_snapshot.length === 1 ? "item" : "items"}
          {offer.lifecycle === "draft" && config.allowed_origins.length === 0
            ? " · Website needed"
            : ""}
        </p>
      </div>
      <div className="sm:text-right">
        <p className="font-mono text-lg font-semibold tracking-tight tabular-nums">
          {formatOfferMoney(offer.baseline_total, config.currency)}
        </p>
        <p className="text-base-content/45 mt-1 text-[10px] tracking-[0.12em] uppercase">
          {cadence}
        </p>
        <p className="text-primary mt-3 text-xs font-semibold">
          {nextAction} →
        </p>
      </div>
    </a>
  );
}
