import { buildEnvelope } from "./envelope";
import type { QuerySpec } from "./descriptors";

async function postCommand<T = void>(
  aggregate: string,
  type: string,
  orgId: string,
  payload: Record<string, unknown> = {},
): Promise<T> {
  const response = await fetch("/api/v1/command", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(buildEnvelope(aggregate, type, orgId, payload)),
  });
  const text = await response.text().catch(() => "");
  if (!response.ok && response.status !== 204) {
    throw new Error(
      text || `[${type}] command was not accepted: ${response.status}`,
    );
  }
  if (!text) return undefined as T;
  return JSON.parse(text) as T;
}

function postQuery<T>(
  aggregate: string,
  type: string,
  orgId: string,
  payload: Record<string, unknown> = {},
  signal?: AbortSignal,
): Promise<T> {
  return fetch("/api/v1/query", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(buildEnvelope(aggregate, type, orgId, payload)),
    signal,
  }).then((response) => {
    if (!response.ok) {
      throw new Error(`[${type}] query was not accepted: ${response.status}`);
    }
    return response.json() as Promise<T>;
  });
}

export function runSpecClient<T>(
  orgId: string,
  spec: QuerySpec<T>,
  signal?: AbortSignal,
): Promise<T> {
  return postQuery<unknown>(
    spec.aggregate,
    spec.type,
    orgId,
    spec.payload,
    signal,
  ).then(spec.map);
}

export function offerClientCommand<T = void>(
  orgId: string,
  type: "CreateOffer" | "UpdateOffer" | "ActivateOffer" | "PauseOffer",
  payload: Record<string, unknown> = {},
): Promise<T> {
  return postCommand<T>("Offer", type, orgId, payload);
}

export function haggleClientCommand<T = void>(
  orgId: string,
  type: "MakeCounterProposal" | "AcceptProposal" | "DeclineHaggleSession",
  payload: Record<string, unknown>,
): Promise<T> {
  return postCommand<T>("HaggleSession", type, orgId, payload);
}
