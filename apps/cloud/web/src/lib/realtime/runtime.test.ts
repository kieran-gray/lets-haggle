import { QueryClient, QueryObserver } from "@tanstack/react-query";
import { describe, expect, it } from "vitest";
import { buildEnvelope } from "@/lib/api/envelope";
import { QuerySubscriptionRegistry } from "./runtime";
import type {
  QuerySubscription,
  RealtimeQueryMetadata,
  RealtimeStatus,
  SubscriptionMessage,
} from "./types";

class FakeTransport {
  registrations: QuerySubscription[] = [];
  unregistrations: string[] = [];
  private messages = new Set<(message: SubscriptionMessage) => void>();

  getStatus(): RealtimeStatus {
    return "open";
  }

  onStatus(listener: (status: RealtimeStatus) => void): () => void {
    listener("open");
    return () => undefined;
  }

  onSubscriptionMessage(
    listener: (message: SubscriptionMessage) => void,
  ): () => void {
    this.messages.add(listener);
    return () => this.messages.delete(listener);
  }

  registerQuery(subscription: QuerySubscription): Promise<SubscriptionMessage> {
    this.registrations.push(subscription);
    return Promise.resolve({
      kind: "Snapshot",
      subscription_id: subscription.subscriptionId,
      seq: 1,
      data: [{ offer_id: "offer_live" }],
    });
  }

  unregisterQuery(subscriptionId: string): Promise<void> {
    this.unregistrations.push(subscriptionId);
    return Promise.resolve();
  }

  emit(message: SubscriptionMessage): void {
    for (const listener of this.messages) listener(message);
  }
}

function meta(): { realtime: RealtimeQueryMetadata } {
  return {
    realtime: {
      scope: "organisation",
      shape: "query",
      query: buildEnvelope("Offer", "ListOffers", "org_123", {}),
      map: (raw) => raw,
    },
  };
}

async function settle(): Promise<void> {
  for (let index = 0; index < 8; index += 1) await Promise.resolve();
}

describe("QuerySubscriptionRegistry", () => {
  it("registers active organisation queries and applies the first snapshot", async () => {
    const queryClient = new QueryClient();
    const transport = new FakeTransport();
    const registry = new QuerySubscriptionRegistry(queryClient, transport);
    registry.start();
    const queryKey = ["org", "org_123", "offers", "list"] as const;
    const observer = new QueryObserver(queryClient, {
      queryKey,
      queryFn: async () => [],
      meta: meta(),
    });
    const unsubscribe = observer.subscribe(() => undefined);

    await settle();

    expect(transport.registrations).toHaveLength(1);
    expect(queryClient.getQueryData(queryKey)).toEqual([
      { offer_id: "offer_live" },
    ]);

    unsubscribe();
    await settle();
    expect(transport.unregistrations).toEqual([
      transport.registrations[0].subscriptionId,
    ]);
    registry.stop();
  });

  it("replaces an active cache entry when a newer snapshot arrives", async () => {
    const queryClient = new QueryClient();
    const transport = new FakeTransport();
    const registry = new QuerySubscriptionRegistry(queryClient, transport);
    registry.start();
    const queryKey = ["org", "org_123", "haggles", "list"] as const;
    const observer = new QueryObserver(queryClient, {
      queryKey,
      queryFn: async () => ({ rows: [] }),
      meta: meta(),
    });
    const unsubscribe = observer.subscribe(() => undefined);
    await settle();

    transport.emit({
      kind: "Snapshot",
      subscription_id: transport.registrations[0].subscriptionId,
      seq: 2,
      data: { rows: [{ session_id: "session_live" }] },
    });
    await settle();

    expect(queryClient.getQueryData(queryKey)).toEqual({
      rows: [{ session_id: "session_live" }],
    });
    unsubscribe();
    registry.stop();
  });
});
