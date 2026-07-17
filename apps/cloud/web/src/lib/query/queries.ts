import { queryOptions } from "@tanstack/react-query";
import type { ActiveOrg } from "@/lib/api";
import {
  haggleSpecs,
  offerSpecs,
  stripeConnectionSpecs,
  type QuerySpec,
} from "@/lib/api/descriptors";
import { runSpecClient } from "@/lib/api/client";
import { buildEnvelope } from "@/lib/api/envelope";
import type { RealtimeQueryMetadata } from "@/lib/realtime/types";
import { queryKeys } from "./keys";

function realtimeMeta<T>(
  orgId: string,
  spec: QuerySpec<T>,
): { realtime: RealtimeQueryMetadata } | undefined {
  if (!spec.realtime) return undefined;
  return {
    realtime: {
      scope: spec.realtime,
      shape: "query",
      query: buildEnvelope(spec.aggregate, spec.type, orgId, spec.payload),
      map: spec.map,
    },
  };
}

function specQuery<T, TKey extends readonly unknown[]>(
  key: TKey,
  orgId: string,
  spec: QuerySpec<T>,
) {
  return queryOptions({
    queryKey: key,
    queryFn: ({ signal }) => runSpecClient(orgId, spec, signal),
    meta: realtimeMeta(orgId, spec),
  });
}

export const offerQueries = {
  list: (org: ActiveOrg) =>
    specQuery(queryKeys.offers.list(org.id), org.id, offerSpecs.list()),
  detail: (org: ActiveOrg, offerId: string) =>
    specQuery(
      queryKeys.offers.detail(org.id, offerId),
      org.id,
      offerSpecs.detail(offerId),
    ),
  workbench: (org: ActiveOrg, offerId?: string) =>
    specQuery(
      queryKeys.offers.workbench(org.id, offerId),
      org.id,
      offerSpecs.workbench(offerId),
    ),
};

export const haggleQueries = {
  list: (org: ActiveOrg) =>
    specQuery(queryKeys.haggles.list(org.id), org.id, haggleSpecs.list()),
  detail: (org: ActiveOrg, sessionId: string) =>
    specQuery(
      queryKeys.haggles.detail(org.id, sessionId),
      org.id,
      haggleSpecs.detail(sessionId),
    ),
};

export const stripeConnectionQueries = {
  list: (org: ActiveOrg) =>
    specQuery(
      queryKeys.stripeConnections.list(org.id),
      org.id,
      stripeConnectionSpecs.list(),
    ),
};
