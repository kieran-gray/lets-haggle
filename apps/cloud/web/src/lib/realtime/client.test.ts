import { afterEach, describe, expect, it, vi } from "vitest";
import { RealtimeClient } from "./client";

class FakeWebSocket {
  static readonly CONNECTING = 0;
  static readonly OPEN = 1;
  static readonly CLOSING = 2;
  static readonly CLOSED = 3;

  static instances: FakeWebSocket[] = [];

  readyState = FakeWebSocket.CONNECTING;
  sent: string[] = [];
  onopen: (() => void) | null = null;
  onmessage: ((event: { data: string }) => void) | null = null;
  onerror: (() => void) | null = null;
  onclose: (() => void) | null = null;

  constructor(
    readonly url: string,
    readonly protocol: string,
  ) {
    FakeWebSocket.instances.push(this);
  }

  open(): void {
    this.readyState = FakeWebSocket.OPEN;
    this.onopen?.();
  }

  send(message: string): void {
    this.sent.push(message);
  }

  receive(message: unknown): void {
    this.onmessage?.({ data: JSON.stringify(message) });
  }

  close(): void {
    if (this.readyState === FakeWebSocket.CLOSED) return;
    this.readyState = FakeWebSocket.CLOSED;
    this.onclose?.();
  }
}

afterEach(() => {
  FakeWebSocket.instances = [];
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

function client(requestTimeoutMs = 10_000): RealtimeClient {
  vi.stubGlobal("WebSocket", FakeWebSocket);
  return new RealtimeClient({
    url: "wss://example.test/realtime",
    orgId: "org_123",
    requestTimeoutMs,
  });
}

describe("RealtimeClient correlated requests", () => {
  it("resolves a subscribe request with its initial snapshot", async () => {
    const realtime = client();
    realtime.start();
    const socket = FakeWebSocket.instances[0];
    socket.open();

    const result = realtime.registerQuery({
      subscriptionId: "offer-detail",
      query: {
        type: "Offer",
        payload: {
          type: "GetOffer",
          payload: {
            organisation_id: "org_123",
            offer_id: "offer_123",
          },
        },
      },
    });
    const request = JSON.parse(socket.sent[0]) as {
      correlation_id: string;
    };
    socket.receive({
      correlation_id: request.correlation_id,
      success: true,
      data: {
        kind: "Snapshot",
        subscription_id: "offer-detail",
        seq: 12,
        data: { name: "Docs" },
      },
      error: null,
    });

    await expect(result).resolves.toEqual({
      kind: "Snapshot",
      subscription_id: "offer-detail",
      seq: 12,
      data: { name: "Docs" },
    });
    realtime.stop();
  });

  it("resolves a stale-only subscribe request with its initial marker", async () => {
    const realtime = client();
    realtime.start();
    const socket = FakeWebSocket.instances[0];
    socket.open();

    const result = realtime.registerQuery({
      subscriptionId: "offers",
      query: {
        type: "Offer",
        payload: {
          type: "ListOffers",
          payload: {
            organisation_id: "org_123",
          },
        },
      },
    });
    const request = JSON.parse(socket.sent[0]) as {
      correlation_id: string;
    };
    socket.receive({
      correlation_id: request.correlation_id,
      success: true,
      data: {
        kind: "Stale",
        subscription_id: "offers",
        seq: 13,
      },
      error: null,
    });

    await expect(result).resolves.toEqual({
      kind: "Stale",
      subscription_id: "offers",
      seq: 13,
    });
    realtime.stop();
  });

  it("rejects pending requests when the socket disconnects", async () => {
    const realtime = client();
    realtime.start();
    const socket = FakeWebSocket.instances[0];
    socket.open();

    const result = realtime.unregisterQuery("offer-detail");
    socket.close();

    await expect(result).rejects.toThrow("Realtime socket disconnected");
    realtime.stop();
  });

  it("rejects a correlated request when its response times out", async () => {
    vi.useFakeTimers();
    const realtime = client(25);
    realtime.start();
    FakeWebSocket.instances[0].open();

    const result = realtime.unregisterQuery("offer-detail");
    const expectation = expect(result).rejects.toThrow(
      "Realtime request timed out",
    );
    await vi.advanceTimersByTimeAsync(25);

    await expectation;
    realtime.stop();
  });
});
