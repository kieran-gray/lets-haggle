import type { ApiQueryEnvelope } from "@/lib/api/envelope";

export type RealtimeScope = "organisation";
export type RealtimeQueryShape = "query";

export interface RealtimeQueryMetadata {
  scope: RealtimeScope;
  shape: RealtimeQueryShape;
  query: ApiQueryEnvelope;
  map: (raw: unknown) => unknown;
}

export interface QuerySubscription {
  subscriptionId: string;
  query: ApiQueryEnvelope;
}

export type SubscriptionMessage =
  | {
      kind: "Snapshot";
      subscription_id: string;
      seq: number;
      data: unknown;
    }
  | {
      kind: "Stale";
      subscription_id: string;
      seq: number;
    }
  | {
      kind: "SubscriptionError";
      subscription_id: string;
      code: string;
    };

export type ClientMessage =
  | { kind: "Ping" }
  | ({
      correlation_id: string;
      kind: "Subscribe";
      subscription_id: string;
    } & ApiQueryEnvelope)
  | {
      correlation_id: string;
      kind: "Unsubscribe";
      subscription_id: string;
    };

export type RealtimeStatus =
  | "idle"
  | "connecting"
  | "open"
  | "reconnecting"
  | "closed";
