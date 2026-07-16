import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import type { ActiveOrg } from "@/lib/api";
import DataView from "@/components/feedback/DataView";
import { haggleQueries } from "@/lib/query/queries";
import { routes } from "@/lib/routes";
import HaggleFilters from "./inbox/HaggleFilters";
import HaggleRow from "./inbox/HaggleRow";
import { inFilter, type InboxFilter } from "./inbox/model";

export default function HaggleInbox({ org }: { org: ActiveOrg }) {
  const query = useQuery(haggleQueries.list(org));
  const [filter, setFilter] = useState<InboxFilter>("owner");

  return (
    <DataView
      query={query}
      loadingLabel="Opening haggles"
      errorMessage="Could not open haggles"
      errorDetail="Check the connection and try again."
      isEmpty={(inbox) => inbox.rows.length === 0}
      empty={
        <section className="border-base-300 bg-base-100 grid min-h-64 place-items-center border p-8 text-center">
          <div className="max-w-sm">
            <div className="border-primary/30 text-primary mx-auto grid size-12 place-items-center border font-mono">
              00
            </div>
            <h2 className="mt-4 text-sm font-semibold">No haggles yet</h2>
            <a href={routes.offers} className="btn btn-primary btn-sm mt-5">
              View offers
            </a>
          </div>
        </section>
      }
    >
      {(inbox) => {
        const rows = inbox.rows.filter((row) => inFilter(row, filter));
        return (
          <div className="space-y-4">
            <HaggleFilters
              rows={inbox.rows}
              filter={filter}
              onChange={setFilter}
            />
            <div className="space-y-2">
              {rows.map((row) => (
                <HaggleRow key={row.session_id} row={row} />
              ))}
              {rows.length === 0 && (
                <div className="border-base-300 text-base-content/55 border-y py-10 text-center text-sm">
                  {filter === "owner"
                    ? "Nothing needs your reply."
                    : "Nothing here."}
                </div>
              )}
            </div>
          </div>
        );
      }}
    </DataView>
  );
}
