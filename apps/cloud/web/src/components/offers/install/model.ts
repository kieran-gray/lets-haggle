export type InstallMode = "launcher" | "custom";
export type WidgetPosition = "br" | "bl" | "tr" | "tl";

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll('"', "&quot;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

function javascriptString(value: string): string {
  return JSON.stringify(value).replaceAll("<", "\\u003c");
}

export function widgetInstallSnippet({
  mode,
  offerId,
  position,
  buttonLabel,
  scriptUrl,
}: {
  mode: InstallMode;
  offerId: string;
  position: WidgetPosition;
  buttonLabel: string;
  scriptUrl: string;
}): string {
  const safeScriptUrl = escapeHtml(scriptUrl);
  const safeOfferId = escapeHtml(offerId);

  if (mode === "launcher") {
    return `<script
  defer
  src="${safeScriptUrl}"
  data-lh-offer="${safeOfferId}"
  data-lh-position="${position}"
></script>`;
  }

  return `${widgetLoaderSnippet(scriptUrl)}\n\n${widgetButtonSnippet({
    offerId,
    buttonLabel,
  })}`;
}

export function widgetButtonSnippet({
  offerId,
  buttonLabel,
}: {
  offerId: string;
  buttonLabel: string;
}): string {
  const label = escapeHtml(buttonLabel.trim() || "Discuss this price");
  const jsOfferId = javascriptString(offerId);

  return `<button type="button" id="lets-haggle-button">
  ${label}
</button>

<script>
  window.addEventListener("DOMContentLoaded", function () {
    var widget = window.LetsHaggle.init({
      offerId: ${jsOfferId},
      launcher: false
    });

    document
      .getElementById("lets-haggle-button")
      .addEventListener("click", function () {
        widget.open();
      });
  });
</script>`;
}

export function widgetCspDirectives(scriptUrl: string): string {
  const origin = new URL(scriptUrl).origin;
  const websocketOrigin = origin.replace(/^http/, "ws");

  return `script-src 'self' ${origin} https://challenges.cloudflare.com;
style-src 'self' 'unsafe-inline';
connect-src 'self' ${origin} ${websocketOrigin} https://challenges.cloudflare.com;
frame-src https://challenges.cloudflare.com;`;
}

export function widgetLoaderSnippet(scriptUrl: string): string {
  return `<script
  defer
  src="${escapeHtml(scriptUrl)}"
  data-lh-auto="false"
></script>`;
}

export function offerIdManifest(
  offers: Array<{ name: string; offerId: string }>,
): string {
  const entries = offers.map(
    ({ name, offerId }) =>
      `  ${javascriptString(name)}: ${javascriptString(offerId)}`,
  );
  return `const letsHaggleOfferIds = {\n${entries.join(",\n")}\n};`;
}
