import { describe, expect, it, vi } from "vitest";

import { createRealtimeConnection, isNewerRealtimeSnapshot } from "./realtime";

class FakeSocket {
  closeCount = 0;
  private readonly messageListeners: Array<(event: { data: unknown }) => void> =
    [];
  private readonly closeListeners: Array<() => void> = [];

  addEventListener(
    type: "message" | "close",
    listener: ((event: { data: unknown }) => void) | (() => void),
  ): void {
    if (type === "message")
      this.messageListeners.push(
        listener as (event: { data: unknown }) => void,
      );
    else this.closeListeners.push(listener as () => void);
  }

  close(): void {
    this.closeCount += 1;
    this.emitClose();
  }

  emitMessage(data: unknown): void {
    for (const listener of this.messageListeners) listener({ data });
  }

  emitClose(): void {
    for (const listener of this.closeListeners) listener();
  }
}

function manualScheduler() {
  let nextId = 1;
  const tasks = new Map<number, () => void>();
  return {
    schedule(callback: () => void): number {
      const id = nextId;
      nextId += 1;
      tasks.set(id, callback);
      return id;
    },
    cancel(id: number): void {
      tasks.delete(id);
    },
    runNext(): void {
      const next = tasks.entries().next().value as
        | [number, () => void]
        | undefined;
      if (!next) return;
      tasks.delete(next[0]);
      next[1]();
    },
    pending(): number {
      return tasks.size;
    },
  };
}

function harness() {
  const scheduler = manualScheduler();
  const sockets: FakeSocket[] = [];
  const receive = vi.fn();
  let eligible = true;
  let recover: (() => void) | null = null;
  const connection = createRealtimeConnection({
    eligible: () => eligible,
    createSocket: () => {
      const socket = new FakeSocket();
      sockets.push(socket);
      return socket as unknown as WebSocket;
    },
    receive,
    schedule: (callback) => scheduler.schedule(callback),
    cancel: (timer) => scheduler.cancel(timer),
    addRecoveryListeners(listener) {
      recover = listener;
      return () => {
        recover = null;
      };
    },
  });
  return {
    connection,
    recover() {
      recover?.();
    },
    receive,
    scheduler,
    sockets,
    setEligible(value: boolean) {
      eligible = value;
    },
  };
}

describe("widget realtime lifecycle", () => {
  it("applies only snapshots that advance the session version", () => {
    expect(isNewerRealtimeSnapshot(undefined, 1)).toBe(true);
    expect(isNewerRealtimeSnapshot(3, 2)).toBe(false);
    expect(isNewerRealtimeSnapshot(3, 3)).toBe(false);
    expect(isNewerRealtimeSnapshot(3, 4)).toBe(true);
  });

  it("opens one socket and reconnects after an unexpected close", () => {
    const { connection, scheduler, sockets } = harness();

    connection.start();
    connection.start();
    expect(sockets).toHaveLength(1);

    sockets[0].emitClose();
    expect(scheduler.pending()).toBe(1);
    scheduler.runNext();
    expect(sockets).toHaveLength(2);

    sockets[0].emitClose();
    expect(scheduler.pending()).toBe(0);
  });

  it("cancels retries on stop and reconnects when started again", () => {
    const { connection, scheduler, sockets } = harness();

    connection.start();
    sockets[0].emitClose();
    expect(scheduler.pending()).toBe(1);

    connection.stop();
    expect(scheduler.pending()).toBe(0);
    scheduler.runNext();
    expect(sockets).toHaveLength(1);

    connection.start();
    expect(sockets).toHaveLength(2);
  });

  it("does not reconnect when an intentional close emits close", () => {
    const { connection, scheduler, sockets } = harness();

    connection.start();
    connection.stop();

    expect(sockets[0].closeCount).toBe(1);
    expect(scheduler.pending()).toBe(0);
  });

  it("ignores stale messages and ineligible reconnects", () => {
    const { connection, receive, scheduler, setEligible, sockets } = harness();

    connection.start();
    sockets[0].emitMessage("current");
    expect(receive).toHaveBeenCalledWith("current");

    sockets[0].emitClose();
    scheduler.runNext();
    sockets[0].emitMessage("stale");
    sockets[1].emitMessage("new");
    expect(receive).not.toHaveBeenCalledWith("stale");
    expect(receive).toHaveBeenCalledWith("new");

    setEligible(false);
    sockets[1].emitClose();
    expect(scheduler.pending()).toBe(0);
  });

  it("replaces a stale socket when the browser returns online or visible", () => {
    const { connection, recover, scheduler, sockets } = harness();

    connection.start();
    recover();

    expect(sockets[0].closeCount).toBe(1);
    expect(sockets).toHaveLength(2);
    expect(scheduler.pending()).toBe(0);

    sockets[1].emitClose();
    expect(scheduler.pending()).toBe(1);
    recover();

    expect(scheduler.pending()).toBe(0);
    expect(sockets).toHaveLength(3);
  });
});
