import {
  createElement,
  Fragment,
  StrictMode,
  useEffect,
  useLayoutEffect,
  useState,
  type ComponentType,
  type ReactNode,
} from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClientProvider } from "@tanstack/react-query";
import { getQueryClient } from "./client";
import { initOrgRealtime, getRealtimeClient } from "@/lib/realtime/runtime";
import type { RealtimeClient } from "@/lib/realtime/client";
import type { RealtimeStatus } from "@/lib/realtime/types";

/**
 * Wraps an island's React tree with the shared QueryClient and ensures the
 * realtime socket for `orgId` is connected. Mounting this anywhere is enough to
 * make subscribed `useQuery` reads live through snapshots or exact stale
 * markers.
 */
export function AppQueryProvider({
  orgId,
  children,
}: {
  orgId: string;
  children: ReactNode;
}) {
  useEffect(() => {
    initOrgRealtime({ orgId });
  }, [orgId]);

  return createElement(
    QueryClientProvider,
    { client: getQueryClient() },
    children,
  );
}

function IslandReveal({
  el,
  children,
}: {
  el: HTMLElement;
  children: ReactNode;
}) {
  useLayoutEffect(() => {
    if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;
    el.style.opacity = "0";
    const raf = requestAnimationFrame(() => {
      el.style.transition = "opacity 200ms ease-out";
      el.style.opacity = "1";
    });
    return () => cancelAnimationFrame(raf);
  }, [el]);
  return createElement(Fragment, null, children);
}

/**
 * Mount a React island under the provider. Standardises the client-only mount
 * pattern (`createRoot` + props from `data-*`) used across the app so islands
 * don't each re-wire the QueryClient and socket.
 */
export function mountIsland<P extends object>(
  el: HTMLElement,
  Component: ComponentType<P>,
  props: P,
  ctx: { orgId: string },
  reveal = true,
): Root {
  initOrgRealtime({ orgId: ctx.orgId });
  const root = createRoot(el);
  const tree = createElement(AppQueryProvider, {
    orgId: ctx.orgId,
    children: createElement(Component, props),
  });
  root.render(
    createElement(
      StrictMode,
      null,
      reveal ? createElement(IslandReveal, { el, children: tree }) : tree,
    ),
  );
  return root;
}

/**
 * Mount an island that needs neither the QueryClient nor the realtime socket
 * (e.g. onboarding, the pipeline editor). No `StrictMode` wrapper, matching the
 * bare `createRoot` these islands used before the shared registry.
 */
export function mountPlain<P extends object>(
  el: HTMLElement,
  Component: ComponentType<P>,
  props: P,
  reveal = true,
): Root {
  const root = createRoot(el);
  const content = createElement(Component, props);
  root.render(
    reveal ? createElement(IslandReveal, { el, children: content }) : content,
  );
  return root;
}

/** Track one socket's connection status, resolving the client lazily (the
 *  provider effect may create it after this child effect runs). */
function useClientStatus(
  getClient: () => RealtimeClient | null,
): RealtimeStatus {
  const [status, setStatus] = useState<RealtimeStatus>(
    () => getClient()?.getStatus() ?? "idle",
  );
  useEffect(() => {
    let unsub: (() => void) | undefined;
    let raf = 0;
    const attach = () => {
      const client = getClient();
      if (client) {
        unsub = client.onStatus(setStatus);
        return;
      }
      raf = requestAnimationFrame(attach);
    };
    attach();
    return () => {
      if (raf) cancelAnimationFrame(raf);
      unsub?.();
    };
  }, [getClient]);
  return status;
}

/** Live connection status for a small "Live / Reconnecting" indicator. */
export function useRealtimeStatus(): RealtimeStatus {
  return useClientStatus(getRealtimeClient);
}
