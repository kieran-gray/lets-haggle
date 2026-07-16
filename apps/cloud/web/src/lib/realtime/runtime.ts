import type { Query, QueryClient, QueryKey } from "@tanstack/react-query";
import { getQueryClient } from "@/lib/query/client";
import { RealtimeClient } from "./client";
import type {
  QuerySubscription,
  RealtimeQueryMetadata,
  RealtimeStatus,
  SubscriptionMessage,
} from "./types";

const INITIAL_RETRY_MS = 500;
const MAX_RETRY_MS = 30_000;

interface SubscriptionTransport {
  getStatus(): RealtimeStatus;
  onStatus(listener: (status: RealtimeStatus) => void): () => void;
  onSubscriptionMessage(
    listener: (message: SubscriptionMessage) => void,
  ): () => void;
  registerQuery(subscription: QuerySubscription): Promise<SubscriptionMessage>;
  unregisterQuery(subscriptionId: string): Promise<void>;
}

interface ActiveSubscription {
  queryHash: string;
  queryKey: QueryKey;
  subscriptionId: string;
  metadata: RealtimeQueryMetadata;
  registered: boolean;
  registering: boolean;
  registrationFailures: number;
  retryTimer: ReturnType<typeof setTimeout> | null;
  applyGeneration: number;
  lastSeq: number;
}

function queryMetadata(meta: unknown): RealtimeQueryMetadata | null {
  if (!meta || typeof meta !== "object") return null;
  const realtime = (meta as Record<string, unknown>).realtime;
  if (!realtime || typeof realtime !== "object") return null;
  const candidate = realtime as Partial<RealtimeQueryMetadata>;
  if (
    candidate.scope !== "organisation" ||
    candidate.shape !== "query" ||
    typeof candidate.map !== "function" ||
    !candidate.query ||
    typeof candidate.query !== "object"
  ) {
    return null;
  }
  return candidate as RealtimeQueryMetadata;
}

export class QuerySubscriptionRegistry {
  private readonly activeByHash = new Map<string, ActiveSubscription>();
  private readonly activeById = new Map<string, ActiveSubscription>();
  private sequence = 0;
  private connectionGeneration = 0;
  private stopCache: (() => void) | null = null;
  private stopStatus: (() => void) | null = null;
  private stopMessages: (() => void) | null = null;

  constructor(
    private readonly queryClient: QueryClient,
    private readonly transport: SubscriptionTransport,
  ) {}

  start(): void {
    if (this.stopCache) return;
    const queryCache = this.queryClient.getQueryCache();
    this.stopCache = queryCache.subscribe(({ query }) => this.reconcile(query));
    this.stopStatus = this.transport.onStatus((status) => {
      if (status !== "open") {
        for (const active of this.activeByHash.values()) {
          this.clearRetry(active);
          active.registered = false;
          active.registrationFailures = 0;
        }
        return;
      }
      this.connectionGeneration += 1;
      for (const active of this.activeByHash.values()) this.register(active);
    });
    this.stopMessages = this.transport.onSubscriptionMessage((message) =>
      this.apply(message),
    );
    for (const query of queryCache.getAll()) this.reconcile(query);
  }

  stop(): void {
    this.stopCache?.();
    this.stopStatus?.();
    this.stopMessages?.();
    this.stopCache = null;
    this.stopStatus = null;
    this.stopMessages = null;
    for (const active of this.activeByHash.values()) {
      this.clearRetry(active);
      if (this.transport.getStatus() === "open")
        void this.transport.unregisterQuery(active.subscriptionId);
    }
    this.activeByHash.clear();
    this.activeById.clear();
  }

  private reconcile(query: Query): void {
    const metadata = queryMetadata(query.meta);
    let active = this.activeByHash.get(query.queryHash);
    if (!metadata || !query.isActive()) {
      if (active) this.remove(active);
      return;
    }
    if (!active) {
      active = {
        queryHash: query.queryHash,
        queryKey: query.queryKey,
        subscriptionId: `sub_organisation_${++this.sequence}`,
        metadata,
        registered: false,
        registering: false,
        registrationFailures: 0,
        retryTimer: null,
        applyGeneration: 0,
        lastSeq: -1,
      };
      this.activeByHash.set(query.queryHash, active);
      this.activeById.set(active.subscriptionId, active);
    } else {
      active.queryKey = query.queryKey;
      active.metadata = metadata;
    }
    this.register(active);
  }

  private register(active: ActiveSubscription): void {
    if (
      active.registered ||
      active.registering ||
      active.retryTimer ||
      this.transport.getStatus() !== "open"
    ) {
      return;
    }
    active.registering = true;
    const generation = this.connectionGeneration;
    void this.transport
      .registerQuery({
        subscriptionId: active.subscriptionId,
        query: active.metadata.query,
      })
      .then((message) => {
        if (
          this.activeByHash.get(active.queryHash) !== active ||
          this.connectionGeneration !== generation ||
          this.transport.getStatus() !== "open"
        ) {
          return;
        }
        if (message.kind === "SubscriptionError") {
          this.registrationFailed(active, generation);
          return;
        }
        active.registered = true;
        active.registrationFailures = 0;
        this.apply(message);
      })
      .catch(() => this.registrationFailed(active, generation))
      .finally(() => {
        active.registering = false;
        if (
          this.activeByHash.get(active.queryHash) === active &&
          !active.registered &&
          !active.retryTimer
        ) {
          this.register(active);
        }
      });
  }

  private registrationFailed(
    active: ActiveSubscription,
    generation: number,
  ): void {
    if (
      this.activeByHash.get(active.queryHash) !== active ||
      this.connectionGeneration !== generation ||
      this.transport.getStatus() !== "open"
    ) {
      return;
    }
    active.registered = false;
    if (active.registrationFailures === 0)
      void this.refresh(active, ++active.applyGeneration);
    this.scheduleRetry(active);
  }

  private scheduleRetry(active: ActiveSubscription): void {
    if (active.retryTimer || this.transport.getStatus() !== "open") return;
    const delay = Math.min(
      INITIAL_RETRY_MS * 2 ** active.registrationFailures,
      MAX_RETRY_MS,
    );
    active.registrationFailures += 1;
    active.retryTimer = setTimeout(() => {
      active.retryTimer = null;
      this.register(active);
    }, delay);
  }

  private clearRetry(active: ActiveSubscription): void {
    if (active.retryTimer) clearTimeout(active.retryTimer);
    active.retryTimer = null;
  }

  private remove(active: ActiveSubscription): void {
    this.clearRetry(active);
    this.activeByHash.delete(active.queryHash);
    this.activeById.delete(active.subscriptionId);
    if (this.transport.getStatus() === "open")
      void this.transport.unregisterQuery(active.subscriptionId);
  }

  private apply(message: SubscriptionMessage): void {
    const active = this.activeById.get(message.subscription_id);
    if (!active) return;
    if (message.kind === "SubscriptionError") {
      active.registered = false;
      void this.refresh(active, ++active.applyGeneration);
      this.scheduleRetry(active);
      return;
    }
    if (message.seq < active.lastSeq) return;
    active.lastSeq = message.seq;
    const generation = ++active.applyGeneration;
    if (message.kind === "Stale") {
      void this.refresh(active, generation);
      return;
    }
    void this.applySnapshot(active, message.data, generation);
  }

  private async refresh(
    active: ActiveSubscription,
    generation: number,
  ): Promise<void> {
    await this.queryClient.cancelQueries(
      { queryKey: active.queryKey, exact: true },
      { silent: true, revert: false },
    );
    if (
      this.activeByHash.get(active.queryHash) === active &&
      active.applyGeneration === generation
    ) {
      await this.queryClient.invalidateQueries({
        queryKey: active.queryKey,
        exact: true,
      });
    }
  }

  private async applySnapshot(
    active: ActiveSubscription,
    data: unknown,
    generation: number,
  ): Promise<void> {
    await this.queryClient.cancelQueries(
      { queryKey: active.queryKey, exact: true },
      { silent: true, revert: false },
    );
    if (
      this.activeByHash.get(active.queryHash) !== active ||
      active.applyGeneration !== generation
    ) {
      return;
    }
    try {
      this.queryClient.setQueryData(active.queryKey, active.metadata.map(data));
    } catch {
      await this.queryClient.invalidateQueries({
        queryKey: active.queryKey,
        exact: true,
      });
    }
  }
}

let orgClient: RealtimeClient | null = null;
let orgRegistry: QuerySubscriptionRegistry | null = null;

function websocketOrigin(): string {
  if (typeof location === "undefined") return "";
  return `${location.protocol === "https:" ? "wss:" : "ws:"}//${location.host}`;
}

function defaultOrgUrl(): string {
  const configured = import.meta.env.PUBLIC_REALTIME_ORG_URL as
    | string
    | undefined;
  const origin = websocketOrigin();
  return configured ?? (origin ? `${origin}/api/realtime-org` : "");
}

export function initOrgRealtime({
  orgId,
  url,
}: {
  orgId: string;
  url?: string;
}): RealtimeClient {
  if (orgClient?.orgId === orgId) return orgClient;
  orgRegistry?.stop();
  orgClient?.stop();
  const client = new RealtimeClient({
    url: url ?? defaultOrgUrl(),
    orgId,
  });
  orgRegistry = new QuerySubscriptionRegistry(getQueryClient(), client);
  orgRegistry.start();
  client.start();
  orgClient = client;
  return client;
}

export function getRealtimeClient(): RealtimeClient | null {
  return orgClient;
}
