const API_SRC =
  "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";

interface TurnstileApi {
  render(
    container: HTMLElement,
    options: {
      sitekey: string;
      action: string;
      appearance: "interaction-only";
      execution: "execute";
      callback(token: string): void;
      "expired-callback"(): void;
      "timeout-callback"(): void;
      "error-callback"(): void;
      "response-field": false;
    },
  ): string;
  execute(container: HTMLElement): void;
  reset(widgetId: string): void;
}

declare global {
  interface Window {
    turnstile?: TurnstileApi;
  }
}

let apiPromise: Promise<TurnstileApi> | null = null;

function loadApi(): Promise<TurnstileApi> {
  if (window.turnstile) return Promise.resolve(window.turnstile);
  if (apiPromise) return apiPromise;

  const pending = new Promise<TurnstileApi>((resolve, reject) => {
    let attempts = 0;
    let script = document.querySelector<HTMLScriptElement>(
      'script[data-lh-turnstile-api],script[src^="https://challenges.cloudflare.com/turnstile/v0/api.js"]',
    );
    const discardInjectedScript = () => {
      if (script?.dataset.lhTurnstileApi !== undefined) script.remove();
    };
    const timer = window.setInterval(() => {
      if (window.turnstile) {
        window.clearInterval(timer);
        resolve(window.turnstile);
      } else if (++attempts > 100) {
        window.clearInterval(timer);
        discardInjectedScript();
        reject(new Error("Verification service did not become ready"));
      }
    }, 100);

    if (!script) {
      script = document.createElement("script");
      script.src = API_SRC;
      script.async = true;
      script.defer = true;
      script.dataset.lhTurnstileApi = "";
      document.head.appendChild(script);
    }
    script.addEventListener(
      "error",
      () => {
        window.clearInterval(timer);
        discardInjectedScript();
        reject(new Error("Verification service could not be loaded"));
      },
      { once: true },
    );
  });

  apiPromise = pending.catch((reason: unknown) => {
    apiPromise = null;
    throw reason;
  });
  return apiPromise;
}

export interface TurnstileGate {
  token(signal?: AbortSignal): Promise<string>;
  reset(): void;
}

function abortError(): DOMException {
  return new DOMException("The operation was aborted", "AbortError");
}

export function createTurnstileGate(
  container: HTMLElement,
  sitekey: string,
  action = "widget-query",
): TurnstileGate {
  let api: TurnstileApi | null = null;
  let widgetId: string | null = null;
  let initPromise: Promise<void> | null = null;
  let currentToken: string | null = null;
  let challengeRunning = false;
  let needsReset = false;
  let waiters: Array<{
    resolve(token: string): void;
    reject(reason: Error): void;
    detach(): void;
  }> = [];

  const rejectWaiters = (reason: Error) => {
    const pending = waiters;
    waiters = [];
    for (const waiter of pending) {
      waiter.detach();
      waiter.reject(reason);
    }
  };

  const deliverToken = (token: string) => {
    const waiter = waiters.shift();
    if (!waiter) {
      currentToken = token;
      return;
    }
    waiter.detach();
    waiter.resolve(token);
  };

  const execute = () => {
    if (
      !api ||
      !widgetId ||
      challengeRunning ||
      needsReset ||
      waiters.length === 0
    )
      return;
    challengeRunning = true;
    api.execute(container);
  };

  const refresh = () => {
    currentToken = null;
    challengeRunning = false;
    needsReset = false;
    if (api && widgetId) api.reset(widgetId);
    execute();
  };

  const initialise = (): Promise<void> => {
    if (api && widgetId) return Promise.resolve();
    if (initPromise) return initPromise;
    initPromise = loadApi()
      .then((loaded) => {
        api = loaded;
        widgetId = loaded.render(container, {
          sitekey,
          action,
          appearance: "interaction-only",
          execution: "execute",
          callback(token) {
            challengeRunning = false;
            needsReset = true;
            deliverToken(token);
          },
          "expired-callback": refresh,
          "timeout-callback": refresh,
          "error-callback"() {
            challengeRunning = false;
            needsReset = true;
            rejectWaiters(new Error("Verification could not be completed"));
          },
          "response-field": false,
        });
      })
      .catch((reason: unknown) => {
        const error =
          reason instanceof Error
            ? reason
            : new Error("Verification could not be loaded");
        rejectWaiters(error);
        throw error;
      })
      .finally(() => {
        initPromise = null;
      });
    return initPromise;
  };

  return {
    token(signal) {
      if (signal?.aborted) return Promise.reject(abortError());
      if (currentToken) {
        const token = currentToken;
        currentToken = null;
        needsReset = true;
        return Promise.resolve(token);
      }
      const promise = new Promise<string>((resolve, reject) => {
        let waiter: (typeof waiters)[number];
        const onAbort = () => {
          const index = waiters.indexOf(waiter);
          if (index >= 0) waiters.splice(index, 1);
          reject(abortError());
        };
        waiter = {
          resolve,
          reject,
          detach: () => signal?.removeEventListener("abort", onAbort),
        };
        signal?.addEventListener("abort", onAbort, { once: true });
        waiters.push(waiter);
      });
      void initialise()
        .then(execute)
        .catch(() => undefined);
      return promise;
    },
    reset: refresh,
  };
}
