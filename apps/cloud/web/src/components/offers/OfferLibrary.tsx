import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import type { ActiveOrg } from "@/lib/api";
import DataView from "@/components/feedback/DataView";
import { offerQueries } from "@/lib/query/queries";
import { routes } from "@/lib/routes";
import OfferCard from "./library/OfferCard";
import OfferFilters, { type OfferFilter } from "./library/OfferFilters";

export default function OfferLibrary({ org }: { org: ActiveOrg }) {
  const query = useQuery(offerQueries.list(org));
  const [filter, setFilter] = useState<OfferFilter>("all");

  return (
    <DataView
      query={query}
      loadingLabel="Opening offers"
      errorMessage="Could not open offers"
      errorDetail="Check the connection and try again."
      isEmpty={(offers) => offers.length === 0}
      empty={
        <section className="border-base-300 bg-base-100 grid min-h-64 place-items-center border p-8 text-center">
          <div className="max-w-sm">
            <div className="border-primary/30 text-primary mx-auto grid size-12 place-items-center border font-mono">
              01
            </div>
            <h2 className="mt-4 text-sm font-semibold">
              Create your first offer
            </h2>
            <a href={routes.newOffer} className="btn btn-primary btn-sm mt-5">
              Create offer
            </a>
          </div>
        </section>
      }
    >
      {(offers) => {
        const visible = offers.filter(
          (offer) => filter === "all" || offer.lifecycle === filter,
        );
        return (
          <div className="space-y-3">
            <OfferFilters
              offers={offers}
              filter={filter}
              onChange={setFilter}
            />
            <div className="space-y-2">
              {visible.map((offer) => (
                <OfferCard key={offer.offer_id} offer={offer} />
              ))}
              {visible.length === 0 && (
                <div className="border-base-300 text-base-content/55 border-y py-10 text-center text-sm">
                  No {filter} offers.
                </div>
              )}
            </div>
          </div>
        );
      }}
    </DataView>
  );
}
