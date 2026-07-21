import { useEffect, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import type { ActiveOrg, Offer } from "@/lib/api";
import Icon from "@/components/Icon";
import DataView from "@/components/feedback/DataView";
import { offerQueries } from "@/lib/query/queries";
import { routes } from "@/lib/routes";
import {
  offerIdManifest,
  widgetButtonSnippet,
  widgetCspDirectives,
  widgetInstallSnippet,
  widgetLoaderSnippet,
  type InstallMode,
  type WidgetPosition,
} from "./install/model";

const positions: Array<{ value: WidgetPosition; label: string }> = [
  { value: "br", label: "Bottom right" },
  { value: "bl", label: "Bottom left" },
  { value: "tr", label: "Top right" },
  { value: "tl", label: "Top left" },
];

async function writeClipboard(value: string): Promise<void> {
  if (!navigator.clipboard?.writeText)
    throw new Error("Copy is not available in this browser");
  await navigator.clipboard.writeText(value);
}

function CopyButton({
  value,
  label,
  quiet = false,
}: {
  value: string;
  label: string;
  quiet?: boolean;
}) {
  const [state, setState] = useState<"idle" | "copied" | "error">("idle");

  useEffect(() => setState("idle"), [value]);

  const copy = async () => {
    try {
      await writeClipboard(value);
      setState("copied");
    } catch {
      setState("error");
    }
  };

  const text =
    state === "copied" ? "Copied" : state === "error" ? "Try again" : label;

  return (
    <button
      type="button"
      className={`btn btn-sm min-h-11 ${
        quiet ? "btn-ghost" : "btn-outline btn-primary"
      }`}
      onClick={() => void copy()}
    >
      <Icon
        name={state === "copied" ? "check" : "clipboard"}
        className="size-4"
      />
      {text}
    </button>
  );
}

function CodeBlock({
  title,
  value,
  copyLabel = "Copy code",
}: {
  title: string;
  value: string;
  copyLabel?: string;
}) {
  return (
    <section className="border-base-300 bg-base-100 overflow-hidden border">
      <header className="border-base-300 flex min-h-14 items-center justify-between gap-4 border-b px-4">
        <span className="text-base-content/45 font-mono text-[10px] font-semibold tracking-[0.14em] uppercase">
          {title}
        </span>
        <CopyButton value={value} label={copyLabel} />
      </header>
      <pre className="bg-base-200 max-h-[28rem] overflow-auto p-5 text-[12px] leading-6">
        <code>{value}</code>
      </pre>
    </section>
  );
}

function StepHeader({
  number,
  title,
  detail,
}: {
  number: number;
  title: string;
  detail: string;
}) {
  return (
    <header className="mb-4 flex gap-3">
      <span className="border-primary/35 text-primary grid size-7 shrink-0 place-items-center border font-mono text-[10px]">
        {number}
      </span>
      <div>
        <h2 className="text-sm font-semibold">{title}</h2>
        <p className="text-base-content/55 mt-1 text-xs leading-5 text-pretty">
          {detail}
        </p>
      </div>
    </header>
  );
}

function OfferNotFound() {
  return (
    <section className="border-base-300 bg-base-100 grid min-h-72 place-items-center border p-8 text-center">
      <div className="max-w-sm">
        <h1 className="text-lg font-semibold tracking-tight">
          This offer is not available
        </h1>
        <p className="text-base-content/55 mt-2 text-sm leading-6">
          It may have been removed, or it belongs to another organisation.
        </p>
        <a href={routes.offers} className="btn btn-primary btn-sm mt-5">
          Return to offers
        </a>
      </div>
    </section>
  );
}

function ReadyAside({
  offer,
  origins,
  csp,
}: {
  offer: Offer;
  origins: string[];
  csp: string;
}) {
  const active = offer.lifecycle === "active";
  const originReady = origins.length > 0;

  return (
    <aside className="space-y-6 lg:sticky lg:top-20">
      <section className="border-base-300 bg-base-100 border p-4">
        <h2 className="text-sm font-semibold">Ready to install?</h2>
        <ul className="mt-4 space-y-3">
          <li className="flex gap-3 text-xs">
            <Icon
              name={active ? "circle-check" : "warning"}
              className={`size-4 shrink-0 ${active ? "text-success" : "text-warning"}`}
            />
            <span>
              <strong className="block">
                Offer {active ? "is active" : `is ${offer.lifecycle}`}
              </strong>
              {!active && (
                <span className="text-base-content/50 mt-1 block leading-5">
                  Activate it before customers can start.
                </span>
              )}
            </span>
          </li>
          <li className="flex gap-3 text-xs">
            <Icon
              name={originReady ? "circle-check" : "warning"}
              className={`size-4 shrink-0 ${originReady ? "text-success" : "text-warning"}`}
            />
            <span>
              <strong className="block">
                {originReady
                  ? "Website is approved"
                  : "Website is not approved"}
              </strong>
              {originReady ? (
                <span className="text-base-content/50 mt-1 block font-mono text-[10px] leading-5 break-all">
                  {origins.join(", ")}
                </span>
              ) : (
                <span className="text-base-content/50 mt-1 block leading-5">
                  Add the exact address where this code will run.
                </span>
              )}
            </span>
          </li>
        </ul>
        <a
          href={routes.offerAccess(offer.offer_id)}
          className="text-primary mt-4 inline-flex min-h-11 items-center text-xs font-semibold"
        >
          Edit website access
        </a>
      </section>

      <section className="border-base-300 border-y py-4">
        <h2 className="text-sm font-semibold">After you paste the code</h2>
        <ol className="mt-4 space-y-3 text-xs">
          {[
            "Publish the page.",
            "Open it in a private browser window.",
            "Confirm the offer name and starting package.",
          ].map((item, index) => (
            <li key={item} className="flex gap-3">
              <span className="text-base-content/40 font-mono text-[10px]">
                {index + 1}
              </span>
              <span>{item}</span>
            </li>
          ))}
        </ol>
      </section>

      <details className="border-base-300 bg-base-100 border">
        <summary className="min-h-11 cursor-pointer px-4 py-3 text-xs font-semibold">
          Strict Content Security Policy
        </summary>
        <div className="border-base-300 border-t p-4">
          <p className="text-base-content/55 text-xs leading-5">
            Merge these sources into your existing policy. Put custom-button
            wiring in a first-party JavaScript file if inline scripts are
            blocked.
          </p>
          <pre className="bg-base-200 mt-3 overflow-auto p-3 text-[9px] leading-5">
            <code>{csp}</code>
          </pre>
          <CopyButton value={csp} label="Copy CSP sources" quiet />
        </div>
      </details>
    </aside>
  );
}

function InstallView({
  offer,
  offers,
  widgetScriptUrl,
}: {
  offer: Offer;
  offers: Offer[];
  widgetScriptUrl: string;
}) {
  const [mode, setMode] = useState<InstallMode>("launcher");
  const [position, setPosition] = useState<WidgetPosition>("br");
  const [buttonLabel, setButtonLabel] = useState("Discuss this price");
  const activeOffers = offers.filter(
    (candidate) => candidate.lifecycle === "active",
  );
  const currentOrigins = offer.configuration.allowed_origins.filter(Boolean);
  const launcherSnippet = widgetInstallSnippet({
    mode: "launcher",
    offerId: offer.offer_id,
    position,
    buttonLabel,
    scriptUrl: widgetScriptUrl,
  });
  const loaderSnippet = widgetLoaderSnippet(widgetScriptUrl);
  const buttonSnippet = widgetButtonSnippet({
    offerId: offer.offer_id,
    buttonLabel,
  });
  const idManifest = offerIdManifest(
    activeOffers.map((candidate) => ({
      name: candidate.configuration.name,
      offerId: candidate.offer_id,
    })),
  );
  const csp = widgetCspDirectives(widgetScriptUrl);

  return (
    <div className="mx-auto w-full max-w-5xl space-y-8">
      <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-primary font-mono text-[10px] font-semibold tracking-[0.16em] uppercase">
            Website installation
          </p>
          <h1 className="mt-2 text-2xl font-semibold tracking-tight text-balance">
            Install {offer.configuration.name}
          </h1>
          <p className="text-base-content/55 mt-2 max-w-2xl text-sm leading-6 text-pretty">
            Choose how customers will open it, then copy and paste the generated
            code.
          </p>
        </div>
        <a
          href={routes.offer(offer.offer_id)}
          className="btn btn-ghost btn-sm shrink-0"
        >
          Edit offer
        </a>
      </header>

      <div className="grid gap-8 lg:grid-cols-[minmax(0,1fr)_17rem] lg:items-start">
        <main className="min-w-0 space-y-8">
          <fieldset>
            <legend className="text-lg font-semibold tracking-tight">
              How should customers open it?
            </legend>
            <div className="mt-4 grid gap-3 sm:grid-cols-2">
              <button
                type="button"
                className={`flex min-h-24 gap-3 border p-4 text-left ${
                  mode === "launcher"
                    ? "border-primary bg-primary/5"
                    : "border-base-300 bg-base-100 hover:border-primary/40"
                }`}
                aria-pressed={mode === "launcher"}
                onClick={() => setMode("launcher")}
              >
                <span
                  className={`mt-0.5 grid size-5 shrink-0 place-items-center border ${
                    mode === "launcher"
                      ? "border-primary bg-primary text-primary-content"
                      : "border-base-300"
                  }`}
                >
                  {mode === "launcher" && (
                    <Icon name="check" className="size-3" />
                  )}
                </span>
                <span>
                  <strong className="block text-sm">
                    Add a floating button
                  </strong>
                  <span className="text-base-content/50 mt-1 block text-xs leading-5">
                    Fastest setup. Places one button in a corner of your site.
                  </span>
                </span>
              </button>
              <button
                type="button"
                className={`flex min-h-24 gap-3 border p-4 text-left ${
                  mode === "custom"
                    ? "border-primary bg-primary/5"
                    : "border-base-300 bg-base-100 hover:border-primary/40"
                }`}
                aria-pressed={mode === "custom"}
                onClick={() => setMode("custom")}
              >
                <span
                  className={`mt-0.5 grid size-5 shrink-0 place-items-center border ${
                    mode === "custom"
                      ? "border-primary bg-primary text-primary-content"
                      : "border-base-300"
                  }`}
                >
                  {mode === "custom" && (
                    <Icon name="check" className="size-3" />
                  )}
                </span>
                <span>
                  <strong className="block text-sm">Use my own buttons</strong>
                  <span className="text-base-content/50 mt-1 block text-xs leading-5">
                    Best for pricing pages. One loader can open all{" "}
                    {activeOffers.length} active{" "}
                    {activeOffers.length === 1 ? "offer" : "offers"}.
                  </span>
                </span>
              </button>
            </div>
          </fieldset>

          {mode === "launcher" ? (
            <>
              <section>
                <StepHeader
                  number={1}
                  title="Choose a corner"
                  detail="The button stays fixed above your page content."
                />
                <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
                  {positions.map((item) => (
                    <button
                      key={item.value}
                      type="button"
                      className={`min-h-11 border px-3 text-xs font-medium ${
                        position === item.value
                          ? "border-primary bg-primary/8 text-primary"
                          : "border-base-300 bg-base-100 hover:border-primary/40"
                      }`}
                      aria-pressed={position === item.value}
                      onClick={() => setPosition(item.value)}
                    >
                      {item.label}
                    </button>
                  ))}
                </div>
              </section>
              <section>
                <StepHeader
                  number={2}
                  title="Copy and paste this code"
                  detail="Add it once, just before the closing body tag on your website."
                />
                <CodeBlock title="Widget code" value={launcherSnippet} />
              </section>
            </>
          ) : (
            <>
              <section>
                <StepHeader
                  number={1}
                  title="Add the shared loader"
                  detail="Paste this once in your site-wide footer or root layout."
                />
                <CodeBlock
                  title="Shared loader"
                  value={loaderSnippet}
                  copyLabel="Copy loader"
                />
              </section>
              <section>
                <StepHeader
                  number={2}
                  title="Copy your offer IDs"
                  detail={`This block contains all ${activeOffers.length} active ${activeOffers.length === 1 ? "offer" : "offers"}.`}
                />
                <CodeBlock
                  title="Offer IDs"
                  value={idManifest}
                  copyLabel="Copy all IDs"
                />
              </section>
              <section>
                <StepHeader
                  number={3}
                  title="Connect a button"
                  detail="Use this example for the current offer. Give each additional button a unique HTML id."
                />
                <div className="mb-4 max-w-sm">
                  <label
                    className="block text-xs font-semibold"
                    htmlFor="button-label"
                  >
                    Button label
                  </label>
                  <input
                    id="button-label"
                    className="input input-bordered mt-2 w-full"
                    value={buttonLabel}
                    onChange={(event) => setButtonLabel(event.target.value)}
                  />
                </div>
                <CodeBlock title="Button code" value={buttonSnippet} />
              </section>
            </>
          )}
        </main>

        <ReadyAside offer={offer} origins={currentOrigins} csp={csp} />
      </div>
    </div>
  );
}

export default function WidgetInstall({
  org,
  offerId,
  widgetScriptUrl,
}: {
  org: ActiveOrg;
  offerId: string;
  widgetScriptUrl: string;
}) {
  const query = useQuery(offerQueries.list(org));

  return (
    <DataView
      query={query}
      loadingLabel="Preparing install code"
      errorMessage="Could not prepare the widget"
      errorDetail="The offer list could not be loaded. Check the connection and try again."
    >
      {(offers) => {
        const offer = offers.find(
          (candidate) => candidate.offer_id === offerId,
        );
        return offer ? (
          <InstallView
            offer={offer}
            offers={offers}
            widgetScriptUrl={widgetScriptUrl}
          />
        ) : (
          <OfferNotFound />
        );
      }}
    </DataView>
  );
}
