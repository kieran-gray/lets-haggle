import { afterEach, describe, expect, it, vi } from "vitest";

interface RenderOptions {
  appearance: string;
  execution: string;
  callback(token: string): void;
}

function apiDouble() {
  let options: RenderOptions | null = null;
  const api = {
    render: vi.fn((_container: HTMLElement, value: RenderOptions) => {
      options = value;
      return "widget-id";
    }),
    execute: vi.fn(),
    reset: vi.fn(),
  };
  return {
    api,
    success(token: string) {
      if (!options) throw new Error("Widget was not rendered");
      options.callback(token);
    },
    options: () => options,
  };
}

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

describe("Turnstile gate", () => {
  it("loads on token demand and claims each token once", async () => {
    const turnstile = apiDouble();
    vi.stubGlobal("window", {
      turnstile: turnstile.api,
      setInterval,
      clearInterval,
    });
    const { createTurnstileGate } = await import("./turnstile");
    const gate = createTurnstileGate({} as HTMLElement, "site-key");

    expect(turnstile.api.render).not.toHaveBeenCalled();
    const first = gate.token();
    await vi.waitFor(() =>
      expect(turnstile.api.execute).toHaveBeenCalledOnce(),
    );
    expect(turnstile.options()).toEqual(
      expect.objectContaining({
        appearance: "interaction-only",
        execution: "execute",
      }),
    );
    turnstile.success("first-token");
    await expect(first).resolves.toBe("first-token");

    const second = gate.token();
    await Promise.resolve();
    expect(turnstile.api.execute).toHaveBeenCalledOnce();
    gate.reset();
    expect(turnstile.api.reset).toHaveBeenCalledWith("widget-id");
    expect(turnstile.api.execute).toHaveBeenCalledTimes(2);
    turnstile.success("second-token");
    await expect(second).resolves.toBe("second-token");
  });

  it("removes an aborted token waiter", async () => {
    const turnstile = apiDouble();
    vi.stubGlobal("window", {
      turnstile: turnstile.api,
      setInterval,
      clearInterval,
    });
    const { createTurnstileGate } = await import("./turnstile");
    const gate = createTurnstileGate({} as HTMLElement, "site-key");
    const controller = new AbortController();

    const token = gate.token(controller.signal);
    controller.abort();

    await expect(token).rejects.toMatchObject({ name: "AbortError" });
    await vi.waitFor(() => expect(turnstile.api.render).toHaveBeenCalledOnce());
    expect(turnstile.api.execute).not.toHaveBeenCalled();
  });

  it("retries after the API script does not load", async () => {
    const errorListeners: Array<() => void> = [];
    const remove = vi.fn();
    const windowDouble: {
      turnstile?: ReturnType<typeof apiDouble>["api"];
      setInterval: typeof setInterval;
      clearInterval: typeof clearInterval;
    } = { setInterval, clearInterval };
    vi.stubGlobal("window", windowDouble);
    vi.stubGlobal("document", {
      querySelector: () => null,
      createElement: () => ({
        dataset: {},
        remove,
        addEventListener: (name: string, listener: () => void) => {
          if (name === "error") errorListeners.push(listener);
        },
      }),
      head: { appendChild: vi.fn() },
    });
    const { createTurnstileGate } = await import("./turnstile");
    const gate = createTurnstileGate({} as HTMLElement, "site-key");

    const first = gate.token();
    await vi.waitFor(() => expect(errorListeners).toHaveLength(1));
    errorListeners[0]();
    await expect(first).rejects.toThrow("could not be loaded");
    expect(remove).toHaveBeenCalledOnce();

    gate.reset();
    const turnstile = apiDouble();
    windowDouble.turnstile = turnstile.api;
    const second = gate.token();
    await vi.waitFor(() =>
      expect(turnstile.api.execute).toHaveBeenCalledOnce(),
    );
    turnstile.success("retry-token");
    await expect(second).resolves.toBe("retry-token");
  });
});
