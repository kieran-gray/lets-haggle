import { useEffect, useMemo, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { navigate } from "astro:transitions/client";
import type {
  ActiveOrg,
  OfferCatalogItemSnapshot,
  OfferConfiguration,
  OfferItemPolicy,
  OfferLifecycle,
  StripeCatalogPrice,
  StripeCatalogProduct,
} from "@/lib/api";
import { offerClientCommand } from "@/lib/api/client";
import { offerQueries } from "@/lib/query/queries";
import { routes } from "@/lib/routes";
import { toast } from "@/lib/toast/store";
import {
  activationBlockers,
  baselineTotal,
  configurationWithStripePrice,
  newItem,
  newOfferConfiguration,
  normalizedConfiguration,
  offerBlockers,
} from "./model";
import CustomerAccessStage from "./workbench/CustomerAccessStage";
import FlexibilityStage from "./workbench/FlexibilityStage";
import OfferSummary from "./workbench/OfferSummary";
import PackageStage from "./workbench/PackageStage";
import BasicsStage from "./workbench/BasicsStage";
import ReviewStage from "./workbench/ReviewStage";
import StageRail, { offerStages } from "./workbench/StageRail";

type Operation = "save" | "activate" | "pause" | null;

function initialStage(offerId?: string): number {
  if (!offerId) return 0;
  const requested = new URLSearchParams(window.location.search).get("stage");
  const requestedIndex = offerStages.findIndex(
    (candidate) => candidate.slug === requested,
  );
  return requestedIndex >= 0 ? requestedIndex : offerStages.length - 1;
}

export default function OfferWorkbench({
  org,
  offerId,
}: {
  org: ActiveOrg;
  offerId?: string;
}) {
  const workbenchQuery = useQuery(offerQueries.workbench(org, offerId));
  const [configuration, setConfiguration] = useState<OfferConfiguration>(() =>
    newOfferConfiguration(org.name),
  );
  const [stage, setStage] = useState(() => initialStage(offerId));
  const [dirty, setDirty] = useState(false);
  const [operation, setOperation] = useState<Operation>(null);
  const [pendingVersion, setPendingVersion] = useState<number | null>(null);
  const [pendingLifecycle, setPendingLifecycle] =
    useState<OfferLifecycle | null>(null);
  const loadedVersion = useRef(0);
  const initializedNewConnection = useRef(false);
  const offer = workbenchQuery.data?.offer ?? null;
  const stripeConnections = workbenchQuery.data?.stripe_connections ?? [];
  const stripeCatalogs = workbenchQuery.data?.stripe_catalogs ?? [];
  const activeStripeConnection = stripeConnections.find(
    (connection) => connection.state === "active",
  );
  const configuredStripeConnection = stripeConnections.find(
    (connection) =>
      connection.stripe_connection_id ===
      configuration.checkout.stripe_connection_id,
  );
  const preferredStripeConnection =
    stripeConnections.find(
      (connection) =>
        connection.state === "active" &&
        connection.environment === "live" &&
        stripeCatalogs.some(
          (catalog) =>
            catalog.stripe_connection_id === connection.stripe_connection_id &&
            catalog.prices.length > 0,
        ),
    ) ??
    stripeConnections.find(
      (connection) =>
        connection.state === "active" &&
        stripeCatalogs.some(
          (catalog) =>
            catalog.stripe_connection_id === connection.stripe_connection_id &&
            catalog.prices.length > 0,
        ),
    );
  const stripeConnection = configuration.checkout.stripe_connection_id
    ? configuredStripeConnection
    : preferredStripeConnection;
  const stripeCatalog = stripeCatalogs.find(
    (catalog) =>
      catalog.stripe_connection_id === stripeConnection?.stripe_connection_id,
  );

  useEffect(() => {
    if (!offer) return;
    if (pendingVersion !== null && offer.config_version >= pendingVersion)
      setPendingVersion(null);
    if (pendingLifecycle !== null && offer.lifecycle === pendingLifecycle)
      setPendingLifecycle(null);
    if (loadedVersion.current === offer.config_version || dirty) return;
    const next = structuredClone(offer.configuration);
    if (!next.merchant_display_name.trim() && org.name.trim()) {
      next.merchant_display_name = org.name.trim();
      setDirty(true);
    }
    setConfiguration(next);
    loadedVersion.current = offer.config_version;
  }, [dirty, offer, org.name, pendingLifecycle, pendingVersion]);

  useEffect(() => {
    if (!dirty) return;
    const guard = (event: BeforeUnloadEvent) => event.preventDefault();
    window.addEventListener("beforeunload", guard);
    return () => window.removeEventListener("beforeunload", guard);
  }, [dirty]);

  useEffect(() => {
    if (
      offerId ||
      initializedNewConnection.current ||
      !preferredStripeConnection
    ) {
      return;
    }
    initializedNewConnection.current = true;
    setConfiguration((current) => ({
      ...current,
      checkout: {
        ...current.checkout,
        stripe_connection_id:
          current.checkout.stripe_connection_id ??
          preferredStripeConnection.stripe_connection_id,
      },
    }));
  }, [offerId, preferredStripeConnection]);

  const change = (next: OfferConfiguration) => {
    setConfiguration(next);
    setDirty(true);
  };

  const updateItem = (
    index: number,
    patch: Partial<OfferCatalogItemSnapshot>,
  ) => {
    setConfiguration((current) => {
      const catalog = [...current.catalog_snapshot];
      catalog[index] = { ...catalog[index], ...patch };
      return { ...current, catalog_snapshot: catalog };
    });
    setDirty(true);
  };

  const updatePolicy = (index: number, patch: Partial<OfferItemPolicy>) => {
    setConfiguration((current) => {
      const policy = [...current.policy];
      policy[index] = { ...policy[index], ...patch };
      return { ...current, policy };
    });
    setDirty(true);
  };

  const selectStripePrice = (
    index: number,
    product: StripeCatalogProduct,
    price: StripeCatalogPrice,
  ) => {
    if (!stripeConnection) return;
    setConfiguration((current) =>
      configurationWithStripePrice(
        current,
        index,
        product,
        price,
        stripeConnection.stripe_connection_id,
        !offerId &&
          !current.catalog_snapshot.some(
            (item) => item.stripe_catalog_price_id,
          ),
      ),
    );
    setDirty(true);
  };

  const addItem = () => {
    const next = newItem();
    change({
      ...configuration,
      catalog_snapshot: [...configuration.catalog_snapshot, next.item],
      policy: [...configuration.policy, next.policy],
    });
  };

  const removeItem = (index: number) => {
    if (configuration.catalog_snapshot.length === 1) return;
    const itemId = configuration.catalog_snapshot[index].item_id;
    change({
      ...configuration,
      catalog_snapshot: configuration.catalog_snapshot.filter(
        (_, itemIndex) => itemIndex !== index,
      ),
      policy: configuration.policy
        .filter((policy) => policy.item_id !== itemId)
        .map((policy) => ({
          ...policy,
          depends_on: policy.depends_on.filter(
            (dependency) => dependency !== itemId,
          ),
        })),
    });
  };

  const draftBlockers = useMemo(
    () => offerBlockers(configuration),
    [configuration],
  );
  const readyBlockers = useMemo(
    () => activationBlockers(configuration),
    [configuration],
  );
  const ownerTotal = baselineTotal(configuration);
  const customerFloor = configuration.catalog_snapshot.reduce((total, item) => {
    const policy = configuration.policy.find(
      (candidate) => candidate.item_id === item.item_id,
    );
    if (!policy || policy.customer_can_remove) return total;
    return total + policy.minimum_unit_amount * policy.minimum_quantity;
  }, 0);
  const customerCeiling = configuration.catalog_snapshot.reduce(
    (total, item) => {
      const policy = configuration.policy.find(
        (candidate) => candidate.item_id === item.item_id,
      );
      return (
        total +
        (policy
          ? policy.maximum_unit_amount * policy.maximum_quantity
          : item.unit_amount * item.quantity)
      );
    },
    0,
  );
  const flexibleItems = configuration.policy.filter(
    (policy) =>
      policy.customer_can_remove ||
      policy.customer_can_suggest_unit_amount ||
      policy.minimum_quantity !== policy.maximum_quantity,
  ).length;

  const save = async () => {
    const normalized = normalizedConfiguration(configuration);
    const blockers = offerBlockers(normalized);
    if (blockers.length) {
      toast.error(blockers[0]);
      const blocker = blockers[0].toLowerCase();
      setStage(
        blocker.includes("item") ||
          blocker.includes("product") ||
          blocker.includes("price")
          ? 0
          : blocker.includes("term") ||
              blocker.includes("origin") ||
              blocker.includes("url")
            ? 3
            : 1,
      );
      return;
    }
    if (
      offer &&
      JSON.stringify(normalized) === JSON.stringify(offer.configuration)
    ) {
      setConfiguration(normalized);
      setDirty(false);
      toast.success("No unsaved changes");
      return;
    }
    setOperation("save");
    try {
      if (!offerId) {
        const result = await offerClientCommand<{ offer_id: string }>(
          org.id,
          "CreateOffer",
          { configuration: normalized },
        );
        toast.success("Offer created");
        await navigate(routes.offer(result.offer_id));
        return;
      }
      if (!offer) return;
      await offerClientCommand(org.id, "UpdateOffer", {
        offer_id: offer.offer_id,
        expected_config_version: offer.config_version,
        configuration: normalized,
      });
      setConfiguration(normalized);
      setDirty(false);
      setPendingVersion(offer.config_version + 1);
      toast.success("Changes saved");
    } catch (reason) {
      toast.error(
        reason instanceof Error ? reason.message : "Changes were not saved",
      );
    } finally {
      setOperation(null);
    }
  };

  const activate = async () => {
    if (!offer || dirty || readyBlockers.length) return;
    setOperation("activate");
    try {
      await offerClientCommand(org.id, "ActivateOffer", {
        offer_id: offer.offer_id,
        expected_config_version: offer.config_version,
      });
      setPendingLifecycle("active");
      toast.success("Offer active");
    } catch (reason) {
      toast.error(
        reason instanceof Error ? reason.message : "The offer remains inactive",
      );
    } finally {
      setOperation(null);
    }
  };

  const pause = async () => {
    if (!offer) return;
    setOperation("pause");
    try {
      await offerClientCommand(org.id, "PauseOffer", {
        offer_id: offer.offer_id,
      });
      setPendingLifecycle("paused");
      toast.success("Offer paused");
    } catch (reason) {
      toast.error(
        reason instanceof Error ? reason.message : "The offer remains active",
      );
    } finally {
      setOperation(null);
    }
  };

  const goTo = (next: number) => {
    setStage(Math.max(0, Math.min(offerStages.length - 1, next)));
    globalThis.requestAnimationFrame(() =>
      document.getElementById("offer-stage")?.focus(),
    );
  };

  if (workbenchQuery.isPending)
    return (
      <div
        className="grid min-h-[32rem] place-items-center"
        aria-label="Loading offer"
      >
        <span className="loading loading-spinner loading-lg text-base-content/30" />
      </div>
    );

  if (workbenchQuery.isError)
    return (
      <section className="border-base-300 bg-base-100 grid min-h-64 place-items-center border p-8 text-center">
        <div>
          <h2 className="text-base font-semibold">Could not open this offer</h2>
          <button
            type="button"
            className="btn btn-outline btn-sm mt-5"
            onClick={() => void workbenchQuery.refetch()}
          >
            Try again
          </button>
        </div>
      </section>
    );

  if (offerId && !offer)
    return (
      <div
        className="grid min-h-64 place-items-center"
        aria-label="Loading offer"
      >
        <span className="loading loading-dots text-primary" />
      </div>
    );

  if (!offerId && !preferredStripeConnection)
    return (
      <section className="border-base-300 bg-base-100 mx-auto grid min-h-[28rem] w-full max-w-3xl place-items-center border p-6 text-center sm:p-10">
        <div className="max-w-md">
          <span className="border-primary/30 text-primary mx-auto grid size-12 place-items-center border">
            <span className="font-mono text-sm font-semibold">01</span>
          </span>
          <p className="text-primary mt-6 font-mono text-[10px] font-semibold tracking-[0.16em] uppercase">
            First setup step
          </p>
          <h2 className="mt-2 text-xl font-semibold tracking-tight text-balance">
            {activeStripeConnection
              ? "Finish importing your Stripe catalog"
              : "Connect Stripe before creating an offer"}
          </h2>
          <p className="text-base-content/55 mt-3 text-sm leading-6 text-pretty">
            {activeStripeConnection
              ? "Your account is connected. Wait for the first Product and Price import to finish, or review the connection if it needs attention."
              : "You only do this once. Lets Haggle will import your Products and Prices, then make them available in every offer."}
          </p>
          <div className="mt-6 flex flex-col justify-center gap-2 sm:flex-row">
            <a
              href={routes.stripeSettings}
              className="btn btn-primary btn-sm min-h-11"
            >
              {activeStripeConnection
                ? "Review Stripe settings"
                : "Connect Stripe"}
            </a>
            <button
              type="button"
              className="btn btn-ghost btn-sm min-h-11"
              onClick={() => void workbenchQuery.refetch()}
            >
              Check again
            </button>
          </div>
        </div>
      </section>
    );

  const lifecycle = pendingLifecycle ?? offer?.lifecycle ?? "draft";
  const syncPending = pendingVersion !== null || pendingLifecycle !== null;
  const canSave = dirty && !draftBlockers.length && !operation && !syncPending;
  const packageIsReady =
    configuration.checkout.mode === "stripe_hosted"
      ? configuration.catalog_snapshot.every(
          (item) => item.stripe_catalog_price_id,
        )
      : configuration.catalog_snapshot.every(
          (item) => item.name.trim() && item.unit_amount >= 0,
        );

  return (
    <div className="grid gap-6 lg:grid-cols-[13rem_minmax(0,45rem)] lg:justify-center xl:grid-cols-[13rem_minmax(0,45rem)_16rem]">
      <StageRail stage={stage} goTo={goTo} />

      <div className="min-w-0">
        <div className="border-base-300 bg-base-100 border">
          <div className="border-base-300 flex items-center justify-between border-b px-4 py-3 lg:hidden">
            <span className="font-mono text-[10px] tracking-[0.14em] uppercase">
              Step {stage + 1} of {offerStages.length}
            </span>
            <span className="text-xs font-semibold">
              {offerStages[stage].short}
            </span>
          </div>

          <div id="offer-stage" tabIndex={-1} className="focus:outline-none">
            {stage === 0 && (
              <PackageStage
                configuration={configuration}
                stripeConnection={stripeConnection}
                stripeCatalog={stripeCatalog}
                ownerTotal={ownerTotal}
                change={change}
                updateItem={updateItem}
                updatePolicy={updatePolicy}
                selectStripePrice={selectStripePrice}
                addItem={addItem}
                removeItem={removeItem}
              />
            )}
            {stage === 1 && (
              <BasicsStage
                configuration={configuration}
                stripeConnection={stripeConnection}
                change={change}
                goToProduct={() => goTo(0)}
              />
            )}
            {stage === 2 && (
              <FlexibilityStage
                configuration={configuration}
                updatePolicy={updatePolicy}
              />
            )}
            {stage === 3 && (
              <CustomerAccessStage
                configuration={configuration}
                change={change}
              />
            )}
            {stage === 4 && (
              <ReviewStage
                configuration={configuration}
                ownerTotal={ownerTotal}
                customerFloor={customerFloor}
                customerCeiling={customerCeiling}
                flexibleItems={flexibleItems}
                readyBlockers={readyBlockers}
                offerExists={Boolean(offer)}
                lifecycle={lifecycle}
                dirty={dirty}
                operation={operation}
                syncPending={syncPending}
                canSave={canSave}
                installHref={
                  offer ? routes.offerInstall(offer.offer_id) : undefined
                }
                goTo={goTo}
                save={save}
                activate={activate}
                pause={pause}
              />
            )}
          </div>

          <footer className="border-base-300 flex items-center justify-between gap-3 border-t p-4 sm:px-7">
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              disabled={stage === 0}
              onClick={() => goTo(stage - 1)}
            >
              Back
            </button>
            {stage < offerStages.length - 1 && (
              <button
                type="button"
                className="btn btn-primary btn-sm min-w-28"
                disabled={!offerId && stage === 0 && !packageIsReady}
                onClick={() => goTo(stage + 1)}
              >
                Continue
              </button>
            )}
          </footer>
        </div>
      </div>

      <OfferSummary
        lifecycle={lifecycle}
        dirty={dirty}
        total={ownerTotal}
        totalReady={
          configuration.checkout.mode === "merchant_managed" ||
          configuration.catalog_snapshot.some(
            (item) => item.stripe_catalog_price_id,
          )
        }
        currency={configuration.currency}
        billingMode={configuration.billing_mode}
        billingInterval={configuration.billing_interval}
        itemCount={configuration.catalog_snapshot.length}
        flexibleItems={flexibleItems}
        blockerCount={readyBlockers.length}
        version={pendingVersion ?? offer?.config_version}
      />
    </div>
  );
}
