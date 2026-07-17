import type { QuerySpec } from "./descriptors";
import { buildEnvelope } from "./envelope";

export interface BackendContext {
  backend: Env["BACKEND"];
  token: string;
  orgId: string;
  publicUrl?: string;
}

export function backendOrigin(publicUrl?: string): Record<string, string> {
  return publicUrl ? { Origin: publicUrl } : {};
}

export function backendHeaders(
  token: string,
  publicUrl?: string,
): Record<string, string> {
  return {
    "Content-Type": "application/json",
    Authorization: `Bearer ${token}`,
    ...backendOrigin(publicUrl),
  };
}

export async function runSpecServer<T>(
  context: BackendContext,
  spec: QuerySpec<T>,
): Promise<T> {
  const response = await context.backend.fetch("http://internal/api/v1/query", {
    method: "POST",
    headers: backendHeaders(context.token, context.publicUrl),
    body: JSON.stringify(
      buildEnvelope(spec.aggregate, spec.type, context.orgId, spec.payload),
    ),
  });
  if (!response.ok) {
    throw new Error(
      `[${spec.type}] query was not accepted: ${response.status}`,
    );
  }
  return spec.map(await response.json());
}
