import { buildEnvelope } from "./envelope";
import type { QuerySpec } from "./descriptors";
import type { StripeConnection, StripeEnvironment } from "./types";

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

export function stripeCatalogClientCommand(
  orgId: string,
  stripeConnectionId: string,
): Promise<{ stripe_catalog_id: string; sync_id: string }> {
  return postCommand("StripeCatalog", "RequestStripeCatalogSync", orgId, {
    stripe_connection_id: stripeConnectionId,
  });
}

export function disconnectStripe(
  orgId: string,
  stripeConnectionId: string,
): Promise<void> {
  return postCommand("StripeConnection", "DisconnectStripeConnection", orgId, {
    stripe_connection_id: stripeConnectionId,
  });
}

interface StripeNangoSession {
  token: string;
  provider: string;
  stripe_connection_id: string;
}

type StripeNangoAbortReason =
  | "window_closed"
  | "popup_blocked"
  | "authorization_failed";

async function postStripeNango<T>(
  action: "session" | "reconnect" | "abort",
  payload: Record<string, unknown>,
): Promise<T> {
  const response = await fetch(`/api/v1/stripe/nango/${action}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  const text = await response.text().catch(() => "");
  if (!response.ok) {
    throw new Error(
      text || `Stripe authorization could not continue (${response.status})`,
    );
  }
  return text ? (JSON.parse(text) as T) : (undefined as T);
}

function nangoErrorType(error: unknown): string {
  if (!error || typeof error !== "object") return "";
  if ("type" in error && typeof error.type === "string") return error.type;
  if (
    "error" in error &&
    error.error &&
    typeof error.error === "object" &&
    "code" in error.error &&
    typeof error.error.code === "string"
  ) {
    return error.error.code;
  }
  return "";
}

async function authorizeLocalStripe(
  session: StripeNangoSession,
): Promise<boolean> {
  const baseUrl =
    import.meta.env.PUBLIC_LH_DEMO_SERVICE_URL ?? "http://localhost:8790";
  const authorizeUrl = new URL("/stripe/authorize", baseUrl);
  authorizeUrl.searchParams.set("token", session.token);
  const popup = window.open(
    authorizeUrl,
    "lets-haggle-demo-stripe",
    "popup,width=720,height=760",
  );
  if (!popup) {
    throw new Error(
      "The Stripe window was blocked. Allow popups and try again.",
    );
  }
  return new Promise<boolean>((resolve, reject) => {
    const expectedOrigin = new URL(baseUrl).origin;
    const timeout = window.setTimeout(() => {
      cleanup();
      popup.close();
      reject(new Error("Stripe authorization timed out. Try again."));
    }, 120_000);
    const closed = window.setInterval(() => {
      if (!popup.closed) return;
      cleanup();
      resolve(false);
    }, 300);
    const onMessage = (event: MessageEvent) => {
      if (
        event.origin !== expectedOrigin ||
        event.source !== popup ||
        !event.data ||
        event.data.type !== "lh-demo-stripe-authorized" ||
        event.data.token !== session.token
      ) {
        return;
      }
      cleanup();
      popup.close();
      if (event.data.success === true) resolve(true);
      else reject(new Error("Stripe authorization did not finish. Try again."));
    };
    const cleanup = () => {
      window.clearTimeout(timeout);
      window.clearInterval(closed);
      window.removeEventListener("message", onMessage);
    };
    window.addEventListener("message", onMessage);
  });
}

async function recordStripeAuthorizationAbort(
  environment: StripeEnvironment,
  stripeConnectionId: string,
  reason: StripeNangoAbortReason,
) {
  await postStripeNango<void>("abort", {
    environment,
    stripe_connection_id: stripeConnectionId,
    reason,
  }).catch(() => undefined);
}

export async function authorizeStripe(
  environment: StripeEnvironment,
  connection?: StripeConnection,
): Promise<boolean> {
  const reconnect =
    connection !== undefined &&
    (connection.state === "active" ||
      (connection.state === "auth_error" &&
        Boolean(connection.stripe_account_id)));
  const session = await postStripeNango<StripeNangoSession>(
    reconnect ? "reconnect" : "session",
    reconnect
      ? {
          environment,
          stripe_connection_id: connection.stripe_connection_id,
        }
      : { environment },
  );
  if (import.meta.env.PUBLIC_LH_DEMO === "true") {
    const completed = await authorizeLocalStripe(session);
    if (!completed) {
      await recordStripeAuthorizationAbort(
        environment,
        session.stripe_connection_id,
        "window_closed",
      );
    }
    return completed;
  }
  const { default: Nango } = await import("@nangohq/frontend");
  const nango = new Nango({ connectSessionToken: session.token });

  try {
    if (reconnect) {
      await nango.reconnect(session.provider, {
        detectClosedAuthWindow: true,
      });
    } else {
      await nango.auth(session.provider, {
        detectClosedAuthWindow: true,
      });
    }
    return true;
  } catch (error) {
    const type = nangoErrorType(error);
    const reason: StripeNangoAbortReason =
      type === "window_closed"
        ? "window_closed"
        : type === "blocked_by_browser"
          ? "popup_blocked"
          : "authorization_failed";
    await recordStripeAuthorizationAbort(
      environment,
      session.stripe_connection_id,
      reason,
    );
    if (type === "window_closed") return false;
    if (type === "blocked_by_browser") {
      throw new Error(
        "The Stripe window was blocked. Allow popups and try again.",
      );
    }
    throw new Error("Stripe authorization did not finish. Try again.");
  }
}
