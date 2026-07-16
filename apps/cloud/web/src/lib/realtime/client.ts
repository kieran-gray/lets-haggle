import type {
  ClientMessage,
  QuerySubscription,
  RealtimeStatus,
  SubscriptionMessage,
} from "./types";

function asSubscriptionMessage(raw: unknown): SubscriptionMessage | null {
  if (!raw || typeof raw !== "object") return null;
  const message = raw as Record<string, unknown>;
  if (typeof message.subscription_id !== "string") return null;

  if (
    message.kind === "Snapshot" &&
    typeof message.seq === "number" &&
    "data" in message
  ) {
    return {
      kind: "Snapshot",
      subscription_id: message.subscription_id,
      seq: message.seq,
      data: message.data,
    };
  }
  if (message.kind === "Stale" && typeof message.seq === "number") {
    return {
      kind: "Stale",
      subscription_id: message.subscription_id,
      seq: message.seq,
    };
  }
  if (
    message.kind === "SubscriptionError" &&
    typeof message.code === "string"
  ) {
    return {
      kind: "SubscriptionError",
      subscription_id: message.subscription_id,
      code: message.code,
    };
  }
  return null;
}

export interface RealtimeOptions {
  /** Full `ws(s)://` URL of the query subscription endpoint. */
  url: string;
  /** Organisation the socket belongs to. */
  orgId: string;
  /** Cap for reconnect backoff. Default 30s. */
  maxBackoffMs?: number;
  /** Heartbeat interval. Default 25s. */
  heartbeatMs?: number;
  /** Correlated request timeout. Default 10s. */
  requestTimeoutMs?: number;
}

const WS_SUBPROTOCOL = "lets-haggle.app";

type StatusListener = (status: RealtimeStatus) => void;
type SubscriptionListener = (message: SubscriptionMessage) => void;

interface PendingRequest {
  resolve: (message: SubscriptionMessage | null) => void;
  reject: (error: Error) => void;
  timeout: ReturnType<typeof setTimeout>;
}

type CorrelatedRequest =
  | Omit<Extract<ClientMessage, { kind: "Subscribe" }>, "correlation_id">
  | Omit<Extract<ClientMessage, { kind: "Unsubscribe" }>, "correlation_id">;

/**
 * A single, resilient websocket to a Durable Object for one organisation.
 *
 * Responsibilities: connect through the authenticated proxy, reconnect with
 * exponential backoff and jitter, detect dead connections with a heartbeat, and
 * correlate subscription requests with server responses. Query snapshots and
 * stale markers are passed to `runtime.ts`.
 */
export class RealtimeClient {
  private ws: WebSocket | null = null;
  private status: RealtimeStatus = "idle";
  private readonly statuses = new Set<StatusListener>();
  private readonly subscriptionMessages = new Set<SubscriptionListener>();
  private readonly pending = new Map<string, PendingRequest>();

  private attempt = 0;
  private stopped = false;
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private heartbeatTimer: ReturnType<typeof setInterval> | null = null;
  private pongTimer: ReturnType<typeof setTimeout> | null = null;
  private requestSequence = 0;

  private readonly maxBackoffMs: number;
  private readonly heartbeatMs: number;
  private readonly requestTimeoutMs: number;

  constructor(private readonly opts: RealtimeOptions) {
    this.maxBackoffMs = opts.maxBackoffMs ?? 30_000;
    this.heartbeatMs = opts.heartbeatMs ?? 25_000;
    this.requestTimeoutMs = opts.requestTimeoutMs ?? 10_000;
  }

  get orgId(): string {
    return this.opts.orgId;
  }

  getStatus(): RealtimeStatus {
    return this.status;
  }

  /** Subscribe to connection-status changes. Returns an unsubscribe fn. */
  onStatus(listener: StatusListener): () => void {
    this.statuses.add(listener);
    listener(this.status);
    return () => this.statuses.delete(listener);
  }

  onSubscriptionMessage(listener: SubscriptionListener): () => void {
    this.subscriptionMessages.add(listener);
    return () => this.subscriptionMessages.delete(listener);
  }

  registerQuery(subscription: QuerySubscription): Promise<SubscriptionMessage> {
    return this.request({
      kind: "Subscribe",
      subscription_id: subscription.subscriptionId,
      ...subscription.query,
    }).then((message) => {
      if (!message)
        throw new Error(
          "Subscribe response did not contain subscription state",
        );
      return message;
    });
  }

  unregisterQuery(subscriptionId: string): Promise<void> {
    return this.request({
      kind: "Unsubscribe",
      subscription_id: subscriptionId,
    }).then(() => undefined);
  }

  /** Open the connection (idempotent) and start listening to browser signals. */
  start(): void {
    if (this.ws || this.reconnectTimer) return;
    this.stopped = false;
    if (typeof window !== "undefined") {
      window.addEventListener("online", this.handleOnline);
      document.addEventListener("visibilitychange", this.handleVisibility);
    }
    this.connect();
  }

  /** Close for good and detach all listeners. */
  stop(): void {
    this.stopped = true;
    this.clearTimers();
    if (typeof window !== "undefined") {
      window.removeEventListener("online", this.handleOnline);
      document.removeEventListener("visibilitychange", this.handleVisibility);
    }
    this.ws?.close();
    this.ws = null;
    this.rejectPending(new Error("Realtime client stopped"));
    this.setStatus("closed");
  }

  // — internals —————————————————————————————————————————————————————————————

  private connect(): void {
    this.setStatus(this.attempt === 0 ? "connecting" : "reconnecting");
    let socket: WebSocket;
    try {
      socket = new WebSocket(this.opts.url, WS_SUBPROTOCOL);
    } catch {
      this.scheduleReconnect();
      return;
    }
    this.ws = socket;

    socket.onopen = () => {
      this.attempt = 0;
      this.setStatus("open");
      this.startHeartbeat();
    };

    socket.onmessage = (e) => {
      // Any frame proves the socket is alive, including a Ping response.
      this.clearPongTimer();
      let raw: unknown;
      try {
        raw = JSON.parse(e.data as string);
      } catch {
        return;
      }
      if (this.handleCorrelatedResponse(raw)) return;
      const subscriptionMessage = asSubscriptionMessage(raw);
      if (subscriptionMessage) {
        for (const listener of this.subscriptionMessages)
          listener(subscriptionMessage);
      }
    };

    socket.onerror = () => socket.close();

    socket.onclose = () => {
      if (this.ws === socket) this.ws = null;
      this.stopHeartbeat();
      this.rejectPending(new Error("Realtime socket disconnected"));
      if (!this.stopped) this.scheduleReconnect();
    };
  }

  private scheduleReconnect(): void {
    if (this.stopped || this.reconnectTimer) return;
    const base = Math.min(1000 * 2 ** this.attempt, this.maxBackoffMs);
    const delay = base / 2 + Math.random() * (base / 2); // 50–100% jitter
    this.attempt += 1;
    this.setStatus("reconnecting");
    this.reconnectTimer = setTimeout(() => {
      this.reconnectTimer = null;
      this.connect();
    }, delay);
  }

  private startHeartbeat(): void {
    this.stopHeartbeat();
    this.heartbeatTimer = setInterval(() => {
      if (!this.ws || this.ws.readyState !== WebSocket.OPEN) return;
      this.send({ kind: "Ping" });
      // No reply before the next beat → assume dead and force a reconnect.
      this.pongTimer = setTimeout(() => this.ws?.close(), this.heartbeatMs);
    }, this.heartbeatMs);
  }

  private request(
    message: CorrelatedRequest,
  ): Promise<SubscriptionMessage | null> {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      return Promise.reject(new Error("Realtime socket is not open"));
    }

    const correlationId = `req_${Date.now()}_${++this.requestSequence}`;
    return new Promise((resolve, reject) => {
      const timeout = setTimeout(() => {
        this.pending.delete(correlationId);
        reject(new Error("Realtime request timed out"));
      }, this.requestTimeoutMs);
      this.pending.set(correlationId, { resolve, reject, timeout });

      const frame = {
        ...message,
        correlation_id: correlationId,
      } as ClientMessage;
      if (!this.send(frame)) {
        clearTimeout(timeout);
        this.pending.delete(correlationId);
        reject(new Error("Failed to send realtime request"));
      }
    });
  }

  private handleCorrelatedResponse(raw: unknown): boolean {
    if (!raw || typeof raw !== "object") return false;
    const response = raw as Record<string, unknown>;
    if (typeof response.correlation_id !== "string") return false;
    const pending = this.pending.get(response.correlation_id);
    if (!pending) return true;

    clearTimeout(pending.timeout);
    this.pending.delete(response.correlation_id);
    if (response.success === true) {
      pending.resolve(asSubscriptionMessage(response.data));
    } else {
      pending.reject(
        new Error(
          typeof response.error === "string"
            ? response.error
            : "Realtime request failed",
        ),
      );
    }
    return true;
  }

  private rejectPending(error: Error): void {
    for (const pending of this.pending.values()) {
      clearTimeout(pending.timeout);
      pending.reject(error);
    }
    this.pending.clear();
  }

  private clearPongTimer(): void {
    if (this.pongTimer) {
      clearTimeout(this.pongTimer);
      this.pongTimer = null;
    }
  }

  private stopHeartbeat(): void {
    if (this.heartbeatTimer) clearInterval(this.heartbeatTimer);
    this.clearPongTimer();
    this.heartbeatTimer = null;
  }

  private clearTimers(): void {
    if (this.reconnectTimer) clearTimeout(this.reconnectTimer);
    this.reconnectTimer = null;
    this.stopHeartbeat();
  }

  private send(msg: ClientMessage): boolean {
    try {
      if (!this.ws || this.ws.readyState !== WebSocket.OPEN) return false;
      this.ws.send(JSON.stringify(msg));
      return true;
    } catch {
      return false;
    }
  }

  private setStatus(status: RealtimeStatus): void {
    if (this.status === status) return;
    this.status = status;
    for (const listener of this.statuses) listener(status);
  }

  private handleOnline = (): void => {
    // Network came back: reconnect now instead of waiting out the backoff.
    if (this.status !== "open") {
      this.attempt = 0;
      this.clearTimers();
      this.connect();
    }
  };

  private handleVisibility = (): void => {
    if (document.visibilityState === "visible" && this.status !== "open") {
      this.attempt = 0;
      this.clearTimers();
      this.connect();
    }
  };
}
