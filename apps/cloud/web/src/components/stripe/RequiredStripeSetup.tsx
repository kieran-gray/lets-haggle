import { useEffect, useRef, useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import Icon from "@/components/Icon";
import type { ActiveOrg, StripeConnection, StripeEnvironment } from "@/lib/api";
import { authorizeStripe, stripeCatalogClientCommand } from "@/lib/api/client";
import { stripeConnectionQueries } from "@/lib/query/queries";
import {
  completedInitialStripeSetup,
  preferredStripeEnvironment,
} from "@/lib/stripe/readiness";

const environmentOptions: Array<{
  value: StripeEnvironment;
  label: string;
  detail: string;
}> = [
  {
    value: "sandbox",
    label: "Test data",
    detail: "Use Stripe sandbox Products and Prices.",
  },
  {
    value: "live",
    label: "Live account",
    detail: "Use the Products and Prices you sell today.",
  },
];

export default function RequiredStripeSetup({
  org,
  initialConnections,
}: {
  org: ActiveOrg;
  initialConnections: StripeConnection[] | null;
}) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const environmentTouched = useRef(false);
  const initialSetupComplete = completedInitialStripeSetup(
    initialConnections ?? [],
  );
  const [released, setReleased] = useState(initialSetupComplete);
  const [environment, setEnvironment] = useState<StripeEnvironment>(() =>
    preferredStripeEnvironment(initialConnections ?? []),
  );
  const [notice, setNotice] = useState<string | null>(null);
  const queryOptions = stripeConnectionQueries.list(org);
  const query = useQuery({
    ...queryOptions,
    staleTime: 15_000,
    ...(initialConnections === null ? {} : { initialData: initialConnections }),
  });
  const connections = query.data ?? initialConnections ?? [];
  const setupComplete = completedInitialStripeSetup(connections);
  const connection = connections.find(
    (candidate) => candidate.environment === environment,
  );

  useEffect(() => {
    if (released) return;
    const dialog = dialogRef.current;
    if (dialog && !dialog.open) dialog.showModal();
  }, [released]);

  useEffect(() => {
    if (environmentTouched.current || !query.data || query.data.length === 0) {
      return;
    }
    setEnvironment(preferredStripeEnvironment(query.data));
  }, [query.data]);

  useEffect(() => {
    if (!setupComplete || released) return;
    const timer = window.setTimeout(() => setReleased(true), 700);
    return () => window.clearTimeout(timer);
  }, [released, setupComplete]);

  useEffect(() => {
    if (
      released ||
      !connection ||
      (connection.state !== "pending" &&
        !(
          connection.state === "active" && connection.catalog?.state !== "ready"
        ))
    ) {
      return;
    }
    const timer = window.setInterval(() => void query.refetch(), 1500);
    return () => window.clearInterval(timer);
  }, [connection, query, released]);

  const authorize = useMutation({
    mutationFn: () => authorizeStripe(environment, connection),
    onSuccess: (completed) => {
      setNotice(
        completed
          ? "Stripe received the authorization. Verifying your account now."
          : "The Stripe window was closed. Nothing changed.",
      );
      void query.refetch();
      window.setTimeout(() => void query.refetch(), 1200);
    },
    onError: (reason) => {
      setNotice(
        reason instanceof Error
          ? reason.message
          : "Stripe authorization could not start. Try again.",
      );
    },
  });
  const synchronize = useMutation({
    mutationFn: async () => {
      if (!connection) throw new Error("Connect Stripe before importing");
      return stripeCatalogClientCommand(
        org.id,
        connection.stripe_connection_id,
      );
    },
    onSuccess: () => {
      setNotice("Import started. You can stay on this screen.");
      void query.refetch();
      window.setTimeout(() => void query.refetch(), 1200);
    },
    onError: (reason) => {
      setNotice(
        reason instanceof Error
          ? reason.message
          : "The catalog could not be imported. Try again.",
      );
    },
  });

  if (released) return null;

  const accountReady = connection?.state === "active";
  const catalogReady =
    connection?.catalog?.last_synced_at != null &&
    connection.catalog.eligible_price_count > 0;
  const waitingForCatalog =
    accountReady &&
    (connection.catalog === null || connection.catalog.state === "syncing");
  const needsCatalogRetry =
    accountReady &&
    (connection.catalog?.state === "attention" ||
      connection.catalog?.state === "ready") &&
    !catalogReady;
  const isBusy =
    authorize.isPending || synchronize.isPending || waitingForCatalog;

  return (
    <dialog
      ref={dialogRef}
      className="modal"
      aria-labelledby="stripe-setup-title"
      aria-describedby="stripe-setup-description"
      onCancel={(event) => event.preventDefault()}
    >
      <div className="border-base-300 bg-base-100 modal-box w-[calc(100%-2rem)] max-w-2xl overflow-hidden border p-0 shadow-none">
        <header className="border-base-300 border-b px-5 py-5 sm:px-7 sm:py-6">
          <p className="text-primary font-mono text-[10px] font-semibold tracking-[0.16em] uppercase">
            Required setup
          </p>
          <h1
            id="stripe-setup-title"
            className="mt-2 text-2xl font-semibold tracking-tight text-balance"
          >
            Bring in your Stripe catalog
          </h1>
          <p
            id="stripe-setup-description"
            className="text-base-content/55 mt-2 max-w-xl text-sm leading-6 text-pretty"
          >
            Connect once. Lets Haggle imports your Products and Prices, then
            uses them to build exact offers and prepare Checkout after an
            agreement.
          </p>
        </header>

        <SetupRail
          accountReady={accountReady}
          catalogReady={catalogReady || setupComplete}
          setupComplete={setupComplete}
        />

        <div className="p-5 sm:p-7">
          {query.isPending ? (
            <div
              className="grid min-h-52 place-items-center"
              aria-label="Checking Stripe setup"
            >
              <div className="text-center">
                <span className="loading loading-spinner text-primary" />
                <p className="text-base-content/50 mt-3 text-sm">
                  Checking your organisation
                </p>
              </div>
            </div>
          ) : query.isError ? (
            <SetupMessage
              icon="warning"
              title="We could not check Stripe"
              detail="Your account has not been changed. Check the connection and try again."
              tone="text-error"
            >
              <button
                type="button"
                className="btn btn-primary btn-sm min-h-11"
                onClick={() => void query.refetch()}
              >
                Try again
              </button>
            </SetupMessage>
          ) : setupComplete ? (
            <SetupMessage
              icon="check"
              title="Your catalog is ready"
              detail="Opening your owner desk so you can create the first offer."
              tone="text-success"
            >
              <span className="loading loading-dots text-success" />
            </SetupMessage>
          ) : (
            <div className="space-y-6">
              <div>
                <p className="text-sm font-semibold">
                  Which catalog do you want to use?
                </p>
                <div
                  className="mt-3 grid gap-2 sm:grid-cols-2"
                  role="radiogroup"
                  aria-label="Stripe catalog environment"
                >
                  {environmentOptions.map((option) => (
                    <button
                      key={option.value}
                      type="button"
                      role="radio"
                      aria-checked={environment === option.value}
                      disabled={authorize.isPending}
                      className={`border p-4 text-left transition-[background-color,border-color,transform] duration-150 active:scale-[0.98] ${
                        environment === option.value
                          ? "border-primary bg-primary/5"
                          : "border-base-300 hover:bg-base-200/45"
                      }`}
                      onClick={() => {
                        environmentTouched.current = true;
                        setEnvironment(option.value);
                        setNotice(null);
                      }}
                    >
                      <span className="block text-sm font-semibold">
                        {option.label}
                      </span>
                      <span className="text-base-content/50 mt-1 block text-xs leading-5">
                        {option.detail}
                      </span>
                    </button>
                  ))}
                </div>
              </div>

              <div className="border-base-300 bg-base-200/30 flex items-start gap-3 border p-4">
                <span
                  className={`mt-1 size-2.5 shrink-0 rounded-full ${
                    accountReady
                      ? "bg-success"
                      : connection?.state === "auth_error"
                        ? "bg-error"
                        : "bg-primary"
                  }`}
                  aria-hidden="true"
                />
                <div className="min-w-0">
                  <p className="text-sm font-semibold">
                    {connectionStateTitle(connection)}
                  </p>
                  {connection?.display_name && (
                    <p className="mt-1 truncate text-sm">
                      {connection.display_name}
                    </p>
                  )}
                  <p className="text-base-content/50 mt-1 text-xs leading-5 text-pretty">
                    {connectionStateDetail(connection)}
                  </p>
                  {notice && (
                    <p
                      className="text-base-content/65 mt-3 text-xs leading-5"
                      aria-live="polite"
                    >
                      {notice}
                    </p>
                  )}
                </div>
              </div>

              <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <p className="text-base-content/45 max-w-sm text-xs leading-5 text-pretty">
                  Lets Haggle reads catalog data and prepares Checkout. Your
                  system continues to own payment webhooks, fulfilment, and
                  payment state.
                </p>
                {needsCatalogRetry ? (
                  <button
                    type="button"
                    className="btn btn-primary btn-sm min-h-11 shrink-0"
                    disabled={synchronize.isPending}
                    onClick={() => synchronize.mutate()}
                  >
                    {synchronize.isPending && (
                      <span className="loading loading-spinner loading-xs" />
                    )}
                    {connection?.catalog?.state === "ready"
                      ? "Check for Prices"
                      : "Try import again"}
                  </button>
                ) : accountReady ? (
                  <button
                    type="button"
                    className="btn btn-primary btn-sm min-h-11 shrink-0"
                    disabled
                  >
                    <span className="loading loading-spinner loading-xs" />
                    Importing catalog
                  </button>
                ) : (
                  <button
                    type="button"
                    className="btn btn-primary btn-sm min-h-11 shrink-0"
                    disabled={isBusy}
                    onClick={() => authorize.mutate()}
                  >
                    {authorize.isPending && (
                      <span className="loading loading-spinner loading-xs" />
                    )}
                    {authorize.isPending
                      ? "Opening Stripe"
                      : connection?.state === "pending"
                        ? "Continue Stripe setup"
                        : connection?.state === "auth_error"
                          ? "Reconnect Stripe"
                          : `Connect ${environment === "live" ? "live" : "test"} Stripe`}
                  </button>
                )}
              </div>
            </div>
          )}
        </div>
      </div>
    </dialog>
  );
}

function connectionStateTitle(connection?: StripeConnection) {
  if (!connection) return "Ready to connect";
  if (connection.state === "pending") return "Waiting for Stripe";
  if (connection.state === "auth_error") return "Authorization needs attention";
  if (connection.state === "disconnected") return "Ready to reconnect";
  if (connection.catalog?.state === "syncing" || !connection.catalog) {
    return "Stripe connected. Importing your catalog";
  }
  if (
    connection.catalog.state === "ready" &&
    connection.catalog.eligible_price_count === 0
  ) {
    return "No Prices found yet";
  }
  if (connection.catalog.state === "attention") {
    return "Catalog import needs attention";
  }
  return "Stripe connected";
}

function connectionStateDetail(connection?: StripeConnection) {
  if (!connection) {
    return "A Stripe authorization window will open. This page will continue automatically when it closes.";
  }
  if (connection.state === "pending") {
    return "Finish the Stripe authorization window. Verification continues here automatically.";
  }
  if (connection.state === "auth_error") {
    return "Reconnect the same Stripe account to continue.";
  }
  if (connection.state === "disconnected") {
    return "Connect this organisation to Stripe to continue.";
  }
  if (!connection.catalog || connection.catalog.state === "syncing") {
    return "Reading Products and Prices from Stripe. This usually takes a few seconds.";
  }
  if (
    connection.catalog.state === "ready" &&
    connection.catalog.eligible_price_count === 0
  ) {
    return "Add an active Price in Stripe, then ask Lets Haggle to check again.";
  }
  if (connection.catalog.state === "attention") {
    return "Stripe is connected, but the first complete catalog import did not finish.";
  }
  return `${connection.catalog.product_count} Products and ${connection.catalog.price_count} Prices are ready.`;
}

function SetupRail({
  accountReady,
  catalogReady,
  setupComplete,
}: {
  accountReady: boolean;
  catalogReady: boolean;
  setupComplete: boolean;
}) {
  return (
    <div className="border-base-300 bg-base-200/35 grid border-b sm:grid-cols-[1fr_auto_1fr_auto_1fr] sm:items-center">
      <RailStep
        index="01"
        label="Account"
        detail={accountReady ? "Connected" : "Connect Stripe"}
        complete={accountReady}
        active={!accountReady}
      />
      <Icon
        name="arrow-right"
        className="text-base-content/20 mx-auto hidden size-4 sm:block"
      />
      <RailStep
        index="02"
        label="Catalog"
        detail={catalogReady ? "Imported" : "Products and Prices"}
        complete={catalogReady}
        active={accountReady && !catalogReady}
      />
      <Icon
        name="arrow-right"
        className="text-base-content/20 mx-auto hidden size-4 sm:block"
      />
      <RailStep
        index="03"
        label="First offer"
        detail="Choose what can move"
        complete={false}
        active={setupComplete}
      />
    </div>
  );
}

function RailStep({
  index,
  label,
  detail,
  complete,
  active,
}: {
  index: string;
  label: string;
  detail: string;
  complete: boolean;
  active: boolean;
}) {
  return (
    <div className="border-base-300 flex items-center gap-3 border-b p-3 last:border-b-0 sm:border-0 sm:px-5">
      <span
        className={`grid size-7 shrink-0 place-items-center border font-mono text-[10px] font-semibold ${
          complete
            ? "border-success bg-success text-success-content"
            : active
              ? "border-primary text-primary"
              : "border-base-300 text-base-content/35"
        }`}
      >
        {complete ? <Icon name="check" className="size-3.5" /> : index}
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

function SetupMessage({
  icon,
  title,
  detail,
  tone,
  children,
}: {
  icon: "check" | "warning";
  title: string;
  detail: string;
  tone: string;
  children: React.ReactNode;
}) {
  return (
    <div className="grid min-h-52 place-items-center text-center">
      <div className="max-w-sm">
        <span
          className={`mx-auto grid size-12 place-items-center border border-current/30 ${tone}`}
        >
          <Icon name={icon} className="size-5" />
        </span>
        <h2 className={`mt-4 text-base font-semibold ${tone}`}>{title}</h2>
        <p className="text-base-content/50 mt-2 text-sm leading-6 text-pretty">
          {detail}
        </p>
        <div className="mt-5 flex justify-center">{children}</div>
      </div>
    </div>
  );
}
