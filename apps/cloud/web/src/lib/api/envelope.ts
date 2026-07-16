/**
 * The backend's command/query wire shape, built in exactly one place. Both
 * transports use it: the SSR transport (`backend.ts`, calling the BACKEND
 * binding) and the browser transport (`client.ts`, calling the `/api/v1/*`
 * proxies). Keeping the nesting here means a change to the envelope can't land in
 * one transport and not the other.
 *
 *   { type: <aggregate>, payload: { type: <message>, payload: { organisation_id, …fields } } }
 */
export interface ApiQueryEnvelope {
  type: string;
  payload: { type: string; payload: Record<string, unknown> };
}

export function buildEnvelope(
  aggregate: string,
  type: string,
  orgId: string,
  payload: Record<string, unknown> = {},
): ApiQueryEnvelope {
  return {
    type: aggregate,
    payload: {
      type,
      payload: { organisation_id: orgId, ...payload },
    },
  };
}
