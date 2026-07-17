import type { StripeConnection, StripeEnvironment } from "@/lib/api/types";

export function completedInitialStripeSetup(
  connections: StripeConnection[],
): boolean {
  return connections.some(
    (connection) =>
      connection.catalog?.last_synced_at !== null &&
      connection.catalog?.last_synced_at !== undefined &&
      connection.catalog.eligible_price_count > 0,
  );
}

export function hasUsableStripeCatalog(
  connections: StripeConnection[],
): boolean {
  return connections.some(
    (connection) =>
      connection.state === "active" &&
      connection.catalog?.state === "ready" &&
      connection.catalog.eligible_price_count > 0,
  );
}

export function preferredStripeEnvironment(
  connections: StripeConnection[],
): StripeEnvironment {
  return (
    connections.find(
      (connection) =>
        connection.state !== "disconnected" &&
        connection.environment === "live",
    )?.environment ??
    connections.find((connection) => connection.state !== "disconnected")
      ?.environment ??
    "sandbox"
  );
}
