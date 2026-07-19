interface RealtimeOptions {
  eligible(): boolean;
  createSocket(): WebSocket;
  receive(data: unknown): void;
  retryDelay?: number;
  schedule?(callback: () => void, delay: number): number;
  cancel?(timer: number): void;
}

export interface RealtimeConnection {
  start(): void;
  stop(): void;
}

export function createRealtimeConnection(
  opts: RealtimeOptions,
): RealtimeConnection {
  const retryDelay = opts.retryDelay ?? 900;
  const schedule =
    opts.schedule ?? ((callback, delay) => window.setTimeout(callback, delay));
  const cancel = opts.cancel ?? ((timer) => window.clearTimeout(timer));
  let active = false;
  let socket: WebSocket | null = null;
  let retryTimer: number | null = null;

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

  return {
    start() {
      active = true;
      connect();
    },
    stop() {
      active = false;
      clearRetry();
      const current = socket;
      socket = null;
      current?.close();
    },
  };
}
