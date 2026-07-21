interface RealtimeOptions {
  eligible(): boolean;
  createSocket(): WebSocket;
  receive(data: unknown): void;
  retryDelay?: number;
  schedule?(callback: () => void, delay: number): number;
  cancel?(timer: number): void;
  addRecoveryListeners?(recover: () => void): () => void;
}

export interface RealtimeConnection {
  start(): void;
  stop(): void;
}

export function isNewerRealtimeSnapshot(
  currentVersion: number | undefined,
  incomingVersion: number,
): boolean {
  return currentVersion === undefined || incomingVersion > currentVersion;
}

function addBrowserRecoveryListeners(recover: () => void): () => void {
  if (typeof window === "undefined" || typeof document === "undefined")
    return () => undefined;
  const handleOnline = () => recover();
  const handleVisibility = () => {
    if (document.visibilityState === "visible") recover();
  };
  window.addEventListener("online", handleOnline);
  document.addEventListener("visibilitychange", handleVisibility);
  return () => {
    window.removeEventListener("online", handleOnline);
    document.removeEventListener("visibilitychange", handleVisibility);
  };
}

export function createRealtimeConnection(
  opts: RealtimeOptions,
): RealtimeConnection {
  const retryDelay = opts.retryDelay ?? 900;
  const schedule =
    opts.schedule ?? ((callback, delay) => window.setTimeout(callback, delay));
  const cancel = opts.cancel ?? ((timer) => window.clearTimeout(timer));
  const addRecoveryListeners =
    opts.addRecoveryListeners ?? addBrowserRecoveryListeners;
  let active = false;
  let socket: WebSocket | null = null;
  let retryTimer: number | null = null;
  let removeRecoveryListeners: (() => void) | null = null;

  const clearRetry = () => {
    if (retryTimer === null) return;
    cancel(retryTimer);
    retryTimer = null;
  };

  const connect = () => {
    if (!active || socket || retryTimer !== null || !opts.eligible()) return;
    let current: WebSocket;
    try {
      current = opts.createSocket();
    } catch {
      retryTimer = schedule(() => {
        retryTimer = null;
        connect();
      }, retryDelay);
      return;
    }
    socket = current;
    current.addEventListener("message", (event) => {
      if (!active || socket !== current) return;
      opts.receive(event.data);
    });
    current.addEventListener("close", () => {
      if (socket !== current) return;
      socket = null;
      if (!active || !opts.eligible()) return;
      clearRetry();
      retryTimer = schedule(() => {
        retryTimer = null;
        connect();
      }, retryDelay);
    });
  };

  const recover = () => {
    if (!active || !opts.eligible()) return;
    clearRetry();
    const current = socket;
    socket = null;
    current?.close();
    connect();
  };

  return {
    start() {
      if (!active) {
        active = true;
        removeRecoveryListeners = addRecoveryListeners(recover);
      }
      connect();
    },
    stop() {
      active = false;
      clearRetry();
      removeRecoveryListeners?.();
      removeRecoveryListeners = null;
      const current = socket;
      socket = null;
      current?.close();
    },
  };
}
