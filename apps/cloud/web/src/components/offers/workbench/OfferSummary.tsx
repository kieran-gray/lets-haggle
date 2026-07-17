import type { OfferLifecycle } from "@/lib/api";
import { formatOfferMoney } from "../model";

function lifecycleTone(lifecycle: OfferLifecycle): string {
  if (lifecycle === "active")
    return "border-success/30 bg-success/10 text-success";
  if (lifecycle === "paused")
    return "border-warning/30 bg-warning/10 text-warning";
  return "border-base-300 bg-base-200 text-base-content/60";
}

export default function OfferSummary({
  lifecycle,
  dirty,
  total,
  totalReady,
  currency,
  billingMode,
  billingInterval,
  itemCount,
  flexibleItems,
  blockerCount,
  version,
}: {
  lifecycle: OfferLifecycle;
  dirty: boolean;
  total: number;
  totalReady: boolean;
  currency: string;
  billingMode: "one_time" | "subscription";
  billingInterval: "month" | "year" | null;
  itemCount: number;
  flexibleItems: number;
  blockerCount: number;
  version?: number;
}) {
  return (
    <aside className="hidden xl:block">
      <div className="border-base-300 bg-base-100 sticky top-20 border p-4">
        <div className="flex items-center justify-between gap-3">
          <span
            className={`border px-2 py-1 text-[10px] font-semibold tracking-[0.1em] uppercase ${lifecycleTone(lifecycle)}`}
          >
            {lifecycle}
          </span>
          {dirty && <span className="text-warning text-[10px]">Unsaved</span>}
        </div>
        <p
          className={`mt-5 font-mono font-semibold tracking-tight ${
            totalReady ? "text-2xl tabular-nums" : "text-lg"
          }`}
        >
          {totalReady ? formatOfferMoney(total, currency) : "Choose a Price"}
        </p>
        <p className="text-base-content/45 mt-1 text-[10px] tracking-[0.1em] uppercase">
          {totalReady
            ? billingMode === "one_time"
              ? "One time"
              : `Per ${billingInterval ?? "term"}`
            : "Starting total"}
        </p>
        <dl className="border-base-300 mt-5 space-y-3 border-t pt-4 text-xs">
          <div className="flex justify-between gap-3">
            <dt className="text-base-content/45">Items</dt>
            <dd className="font-mono">{itemCount}</dd>
          </div>
          <div className="flex justify-between gap-3">
            <dt className="text-base-content/45">Flexible</dt>
            <dd className="font-mono">{flexibleItems}</dd>
          </div>
          <div className="flex justify-between gap-3">
            <dt className="text-base-content/45">Setup</dt>
            <dd>{blockerCount ? `${blockerCount} left` : "Ready"}</dd>
          </div>
        </dl>
        {version && (
          <p className="text-base-content/35 mt-5 font-mono text-[10px]">
            Version {version}
          </p>
        )}
      </div>
    </aside>
  );
}
