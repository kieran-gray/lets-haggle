import type { RealtimeScope } from "@/lib/realtime/types";
import type {
  Offer,
  OwnerHaggle,
  OwnerHaggleInbox,
  StripeConnection,
  OfferWorkbenchReadModel,
} from "./types";

export interface QuerySpec<T> {
  aggregate: string;
  type: string;
  payload: Record<string, unknown>;
  map: (raw: unknown) => T;
  realtime?: RealtimeScope;
}

export const offerSpecs = {
  list: (): QuerySpec<Offer[]> => ({
    aggregate: "Offer",
    type: "ListOffers",
    payload: {},
    map: (raw) => raw as Offer[],
    realtime: "organisation",
  }),
  detail: (offerId: string): QuerySpec<Offer | null> => ({
    aggregate: "Offer",
    type: "GetOffer",
    payload: { offer_id: offerId },
    map: (raw) => raw as Offer | null,
    realtime: "organisation",
  }),
  workbench: (offerId?: string): QuerySpec<OfferWorkbenchReadModel> => ({
    aggregate: "Offer",
    type: "GetOfferWorkbench",
    payload: { offer_id: offerId ?? null },
    map: (raw) => raw as OfferWorkbenchReadModel,
    realtime: "organisation",
  }),
};

export const haggleSpecs = {
  list: (): QuerySpec<OwnerHaggleInbox> => ({
    aggregate: "HaggleSession",
    type: "ListOwnerHaggles",
    payload: {},
    map: (raw) => raw as OwnerHaggleInbox,
    realtime: "organisation",
  }),
  detail: (sessionId: string): QuerySpec<OwnerHaggle> => ({
    aggregate: "HaggleSession",
    type: "GetOwnerHaggle",
    payload: { session_id: sessionId },
    map: (raw) => raw as OwnerHaggle,
  }),
};

export const stripeConnectionSpecs = {
  list: (): QuerySpec<StripeConnection[]> => ({
    aggregate: "StripeConnection",
    type: "ListStripeConnections",
    payload: {},
    map: (raw) => raw as StripeConnection[],
    realtime: "organisation",
  }),
};
