import { QueryClient } from "@tanstack/react-query";

/**
 * The app's single QueryClient. It is a **module singleton** so every React
 * island (each mounted with its own `createRoot`) and the framework-agnostic
 * realtime layer all read and write the same cache. It survives Astro view-
 * transition soft navigations because the module is only evaluated once per
 * document load.
 *
 * Defaults assume query subscriptions are the primary freshness signal, so we
 * lean on a generous `staleTime` and turn off noisy refetch triggers rather than
 * polling.
 */
function makeQueryClient(): QueryClient {
  return new QueryClient({
    defaultOptions: {
      queries: {
        // Active reads receive websocket snapshots or exact stale markers, so
        // treat them as fresh for a while and avoid redundant network chatter.
        staleTime: 30_000,
        gcTime: 5 * 60_000,
        // The websocket already pushes changes. Keep reconnect-refetch as a
        // safety net for reads without subscription coverage.
        refetchOnWindowFocus: false,
        refetchOnReconnect: true,
        retry: 2,
        retryDelay: (attempt) => Math.min(1000 * 2 ** attempt, 30_000),
      },
      mutations: {
        retry: 0,
      },
    },
  });
}

let client: QueryClient | undefined;

/** Get (or lazily create) the shared QueryClient. */
export function getQueryClient(): QueryClient {
  if (!client) client = makeQueryClient();
  return client;
}
