import type { Offer, OfferLifecycle } from "@/lib/api";

export type OfferFilter = "all" | OfferLifecycle;

export default function OfferFilters({
  offers,
  filter,
  onChange,
}: {
  offers: Offer[];
  filter: OfferFilter;
  onChange: (filter: OfferFilter) => void;
}) {
  const statuses = (["all", "active", "draft", "paused"] as const).filter(
    (status) =>
      status === "all" ||
      status === filter ||
      offers.some((offer) => offer.lifecycle === status),
  );

  return (
    <div className="flex flex-wrap gap-1" aria-label="Filter offers">
      {statuses.map((status) => {
        const count =
          status === "all"
            ? offers.length
            : offers.filter((offer) => offer.lifecycle === status).length;
        return (
          <button
            key={status}
            type="button"
            className={`btn btn-sm ${filter === status ? "btn-primary" : "btn-ghost"}`}
            aria-pressed={filter === status}
            onClick={() => onChange(status)}
          >
            <span className="capitalize">{status}</span>
            <span className="font-mono text-[10px] opacity-60">{count}</span>
          </button>
        );
      })}
    </div>
  );
}
