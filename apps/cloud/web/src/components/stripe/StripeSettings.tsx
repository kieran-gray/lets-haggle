import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import Icon from "@/components/Icon";
import type { ActiveOrg, StripeConnection, StripeEnvironment } from "@/lib/api";
import {
  authorizeStripe,
  disconnectStripe,
  stripeCatalogClientCommand,
} from "@/lib/api/client";
import { stripeConnectionQueries } from "@/lib/query/queries";
import { routes } from "@/lib/routes";
import { toast } from "@/lib/toast/store";

const environments: Array<{
  value: StripeEnvironment;
  label: string;
}> = [
  { value: "sandbox", label: "Sandbox" },
  { value: "live", label: "Live" },
];

function stateCopy(connection?: StripeConnection) {
  if (!connection) {
    return {
      label: "Not connected",
      detail: "Install the Lets Haggle Stripe App into an existing account.",
      tone: "text-base-content/50",
      marker: "border-base-300",
    };
  }
  switch (connection.state) {
    case "active":
      return {
        label: "Account verified",
        detail:
          "Lets Haggle can read this account's catalog and prepare Checkout.",
        tone: "text-success",
        marker: "border-success bg-success",
      };
    case "auth_error":
      return {
        label: "Authorization needs attention",
        detail:
          "Reconnect Stripe to restore catalog access and Checkout preparation.",
        tone: "text-error",
        marker: "border-error bg-error",
      };
    case "pending":
      return {
        label: "Waiting for Stripe",
        detail:
          "Finish the Stripe install window. Verification follows automatically.",
        tone: "text-primary",
        marker: "border-primary bg-primary",
      };
    case "disconnected":
      return {
        label: "Disconnected",
        detail: "Connect Stripe again to use its catalog in new offers.",
        tone: "text-base-content/50",
        marker: "border-base-300",
      };
  }
}

function actionLabel(connection?: StripeConnection) {
  if (!connection) return "Connect Stripe";
  if (connection.state === "active") return "Reconnect";
  if (connection.state === "auth_error" && connection.stripe_account_id) {
    return "Reconnect Stripe";
  }
  if (connection.state === "pending") return "Continue setup";
  return "Connect Stripe";
}

function catalogCopy(connection?: StripeConnection) {
  if (connection?.state !== "active") {
    return {
      label: "Catalog unavailable",
      detail: "Connect and verify Stripe before importing Products and Prices.",
      tone: "text-base-content/45",
    };
  }
  switch (connection.catalog?.state) {
    case "syncing":
      return {
        label: "Refreshing catalog",
        detail: "Reading the current Products and Prices from Stripe.",
        tone: "text-primary",
      };
    case "ready":
      if (connection.catalog.eligible_price_count === 0) {
        return {
          label: "No usable Prices yet",
          detail:
            "Add an active fixed one-time, monthly, or yearly Price in Stripe, then refresh.",
          tone: "text-warning",
        };
      }
      return {
        label: "Catalog ready",
        detail: `${connection.catalog.product_count} Products · ${connection.catalog.eligible_price_count} usable Prices`,
        tone: "text-success",
      };
    case "attention":
      return {
        label: "Catalog needs attention",
        detail:
          "The previous snapshot is unchanged. Refresh it when Stripe access is restored.",
        tone: "text-error",
      };
    default:
      return {
        label: "Catalog not synchronized",
        detail: "Import Products and Prices from this verified account.",
        tone: "text-base-content/45",
      };
  }
}

function formatSyncTime(value?: string | null) {
  if (!value) return null;
  const timestamp = new Date(value);
  if (Number.isNaN(timestamp.getTime())) return null;
  return new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(timestamp);
}

export default function StripeSettings({ org }: { org: ActiveOrg }) {
  const query = useQuery(stripeConnectionQueries.list(org));
  const [selectedEnvironment, setSelectedEnvironment] =
    useState<StripeEnvironment | null>(null);
  const environment =
    selectedEnvironment ??
    query.data?.find(
      (candidate) =>
        candidate.state === "active" && candidate.environment === "live",
    )?.environment ??
    query.data?.find((candidate) => candidate.state === "active")
      ?.environment ??
    "sandbox";
  const connection = query.data?.find(
    (candidate) => candidate.environment === environment,
  );
  const state = stateCopy(connection);
  const catalog = catalogCopy(connection);
  const authorize = useMutation({
    mutationFn: () => authorizeStripe(environment, connection),
    onSuccess: (completed) => {
      if (!completed) {
        toast.info("Stripe authorization was closed");
        return;
      }
      toast.success("Stripe authorization received. Verifying the account.");
      void query.refetch();
      window.setTimeout(() => void query.refetch(), 1200);
    },
    onError: (reason) => {
      toast.error(
        reason instanceof Error
          ? reason.message
          : "Stripe authorization could not start",
      );
    },
  });
  const synchronize = useMutation({
    mutationFn: async () => {
      if (!connection) throw new Error("Connect Stripe before refreshing");
      return stripeCatalogClientCommand(
        org.id,
        connection.stripe_connection_id,
      );
    },
    onSuccess: () => {
      toast.success("Stripe catalog refresh started");
      void query.refetch();
      window.setTimeout(() => void query.refetch(), 1200);
    },
    onError: (reason) => {
      toast.error(
        reason instanceof Error
          ? reason.message
          : "Stripe catalog refresh could not start",
      );
    },
  });
  const disconnect = useMutation({
    mutationFn: async () => {
      if (!connection) return;
      await disconnectStripe(org.id, connection.stripe_connection_id);
    },
    onSuccess: () => {
      toast.success("Stripe disconnected");
      void query.refetch();
    },
    onError: (reason) => {
      toast.error(
        reason instanceof Error
          ? reason.message
          : "Stripe could not be disconnected",
      );
    },
  });

  if (query.isPending) {
    return (
      <section
        className="border-base-300 bg-base-100 mx-auto min-h-64 w-full max-w-3xl animate-pulse border"
        aria-label="Loading Stripe connection"
      />
    );
  }

  if (query.isError) {
    return (
      <section className="border-error/35 bg-base-100 mx-auto flex w-full max-w-3xl items-center justify-between gap-4 border p-4">
        <div>
          <p className="text-error text-sm font-semibold">
            Could not check Stripe
          </p>
          <p className="text-base-content/50 mt-1 text-xs">
            Try loading the organisation connection again.
          </p>
        </div>
        <button
          type="button"
          className="btn btn-outline btn-sm"
          onClick={() => void query.refetch()}
        >
          Try again
        </button>
      </section>
    );
  }

  return (
    <section className="border-base-300 bg-base-100 mx-auto w-full max-w-3xl border">
      <div className="border-base-300 flex flex-col gap-4 border-b p-4 sm:flex-row sm:items-start sm:justify-between sm:p-5">
        <div className="max-w-lg">
          <p className="text-primary font-mono text-[10px] font-semibold tracking-[0.16em] uppercase">
            Stripe app
          </p>
          <h2 className="mt-2 text-lg font-semibold tracking-tight text-balance">
            One account for every offer
          </h2>
          <p className="text-base-content/55 mt-2 text-sm leading-5 text-pretty">
            Products and Prices stay in Stripe. Lets Haggle imports a read-only
            catalog and prepares Checkout only after an agreement.
          </p>
        </div>

        <div
          role="tablist"
          aria-label="Stripe environment"
          className="border-base-300 bg-base-200/60 grid grid-cols-2 border p-1"
        >
          {environments.map((item) => (
            <button
              key={item.value}
              type="button"
              role="tab"
              aria-selected={environment === item.value}
              className={`min-h-10 px-3 text-xs font-semibold transition-[background-color,color,transform] duration-150 active:scale-[0.97] ${
                environment === item.value
                  ? "bg-base-content text-base-100"
                  : "text-base-content/55 hover:text-base-content"
              }`}
              onClick={() => setSelectedEnvironment(item.value)}
            >
              {item.label}
            </button>
          ))}
        </div>
      </div>

      <div className="grid gap-5 p-4 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center sm:p-5">
        <div className="flex min-w-0 items-start gap-3">
          <span
            className={`mt-1 size-3 shrink-0 rounded-full border ${state.marker}`}
            aria-hidden="true"
          />
          <div className="min-w-0">
            <p className={`text-sm font-semibold ${state.tone}`}>
              {state.label}
            </p>
            {connection?.display_name && (
              <p className="mt-2 truncate text-sm font-semibold">
                {connection.display_name}
              </p>
            )}
            <p className="text-base-content/50 mt-2 max-w-xl text-xs leading-5 text-pretty">
              {state.detail}
            </p>
          </div>
        </div>

        <div className="flex flex-col gap-2">
          <button
            type="button"
            className={`btn btn-sm min-h-11 min-w-36 ${
              connection?.state === "active" ? "btn-ghost" : "btn-primary"
            }`}
            disabled={authorize.isPending}
            onClick={() => authorize.mutate()}
          >
            {authorize.isPending && (
              <span className="loading loading-spinner loading-xs" />
            )}
            {authorize.isPending ? "Opening Stripe" : actionLabel(connection)}
          </button>
          {connection?.state === "active" && (
            <>
              <button
                type="button"
                className="btn btn-outline btn-sm min-h-11 min-w-36"
                disabled={
                  synchronize.isPending ||
                  connection.catalog?.state === "syncing"
                }
                onClick={() => synchronize.mutate()}
              >
                {(synchronize.isPending ||
                  connection.catalog?.state === "syncing") && (
                  <span className="loading loading-spinner loading-xs" />
                )}
                {connection.catalog?.state === "syncing"
                  ? "Refreshing"
                  : "Refresh catalog"}
              </button>
              <button
                type="button"
                className="btn btn-ghost btn-sm text-error min-h-10"
                disabled={disconnect.isPending}
                onClick={() => {
                  if (
                    window.confirm(
                      "Disconnect Stripe? Existing offers and agreements stay unchanged, but new Checkout preparation will stop.",
                    )
                  ) {
                    disconnect.mutate();
                  }
                }}
              >
                {disconnect.isPending ? "Disconnecting" : "Disconnect"}
              </button>
            </>
          )}
        </div>
      </div>

      <div className="border-base-300 grid gap-3 border-t px-4 py-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center sm:px-5">
        <div>
          <p className={`text-xs font-semibold ${catalog.tone}`}>
            {catalog.label}
          </p>
          <p className="text-base-content/50 mt-1 text-xs leading-5">
            {catalog.detail}
          </p>
        </div>
        {formatSyncTime(connection?.catalog?.last_synced_at) && (
          <p className="text-base-content/40 font-mono text-[10px]">
            Last refreshed {formatSyncTime(connection?.catalog?.last_synced_at)}
          </p>
        )}
      </div>

      {connection?.state === "active" &&
        connection.catalog?.state === "ready" &&
        connection.catalog.eligible_price_count > 0 && (
          <div className="border-base-300 bg-success/5 flex flex-col gap-3 border-t px-4 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-5">
            <div>
              <p className="text-success text-sm font-semibold">
                Ready to build offers
              </p>
              <p className="text-base-content/50 mt-1 text-xs leading-5">
                Your imported catalog is available throughout the owner desk.
              </p>
            </div>
            <a
              href={routes.newOffer}
              className="btn btn-primary btn-sm min-h-11"
            >
              Create offer
            </a>
          </div>
        )}

      <div className="border-base-300 bg-base-200/35 grid border-t sm:grid-cols-[1fr_auto_1fr_auto_1fr] sm:items-center">
        <PaymentRailStep
          index="01"
          label="Account"
          detail={connection?.state === "active" ? "Verified" : "Connect first"}
          active={connection?.state === "active"}
        />
        <Icon
          name="arrow-right"
          className="text-base-content/25 mx-auto hidden size-4 sm:block"
        />
        <PaymentRailStep
          index="02"
          label="Catalog"
          detail={
            connection?.catalog?.state === "ready" &&
            connection.catalog.eligible_price_count > 0
              ? "Imported"
              : "Products and Prices"
          }
          active={
            connection?.catalog?.state === "ready" &&
            connection.catalog.eligible_price_count > 0
          }
        />
        <Icon
          name="arrow-right"
          className="text-base-content/25 mx-auto hidden size-4 sm:block"
        />
        <PaymentRailStep
          index="03"
          label="Offers"
          detail="Choose imported Prices"
          active={
            connection?.state === "active" &&
            connection.catalog?.state === "ready" &&
            connection.catalog.eligible_price_count > 0
          }
        />
      </div>
    </section>
  );
}

function PaymentRailStep({
  index,
  label,
  detail,
  active = false,
}: {
  index: string;
  label: string;
  detail: string;
  active?: boolean;
}) {
  return (
    <div className="border-base-300 flex items-center gap-3 border-b p-3 last:border-b-0 sm:border-0 sm:px-4">
      <span
        className={`font-mono text-[10px] font-semibold ${
          active ? "text-success" : "text-base-content/35"
        }`}
      >
        {index}
      </span>
      <span>
        <strong className="block text-xs font-semibold">{label}</strong>
        <span className="text-base-content/45 mt-0.5 block text-[11px]">
          {detail}
        </span>
      </span>
    </div>
  );
}
