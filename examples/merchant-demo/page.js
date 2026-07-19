const config = window.HAGGLE_PAGE_CONFIG;

if (!config) {
  throw new Error("HAGGLE_PAGE_CONFIG is missing. Check config.js.");
}

const select = (selector) => document.querySelector(selector);
const selectAll = (selector) => document.querySelectorAll(selector);

function text(selector, value) {
  for (const element of selectAll(selector)) {
    element.textContent = value ?? "";
  }
}

function moneyFormatter(offer) {
  return new Intl.NumberFormat(offer.locale ?? "en-GB", {
    style: "currency",
    currency: offer.currency ?? "GBP",
    maximumFractionDigits: 0,
  });
}

function renderPage() {
  const { page, merchant, offer, widget } = config;
  const formatter = moneyFormatter(offer);
  const itemTotal = offer.items.reduce(
    (sum, item) => sum + Number(item.amount ?? 0),
    0,
  );
  const total = Number(offer.total ?? itemTotal);

  document.title = page.title;
  select('meta[name="description"]').content = page.description;

  text("[data-merchant-short-name]", merchant.shortName);
  text("[data-merchant-name]", merchant.name);
  text("[data-merchant-descriptor]", merchant.descriptor);
  text("[data-merchant-location]", merchant.location);
  text("[data-merchant-availability]", merchant.availability);
  text("[data-offer-reference]", offer.reference);
  text("[data-offer-cadence]", offer.cadence);
  text("[data-offer-eyebrow]", offer.eyebrow);
  text("[data-offer-headline]", offer.headline);
  text("[data-offer-introduction]", offer.introduction);
  text("[data-offer-name]", offer.name);
  text("[data-offer-description]", offer.description);
  text("[data-offer-total]", formatter.format(total));
  text("[data-haggle-label]", widget.buttonLabel);
  text("[data-response-time]", offer.responseTime);
  text("[data-footer-name]", merchant.name);
  text("[data-footer-email]", merchant.email);
  text("[data-negotiable-summary]", offer.negotiable.join(", "));

  const email = select("[data-footer-email]");
  email.href = `mailto:${merchant.email}`;

  const listedLink = select("[data-fixed-price-link]");
  listedLink.textContent = offer.fixedPriceLabel;
  listedLink.href = offer.fixedPriceUrl;

  const itemList = select("[data-offer-items]");
  itemList.replaceChildren(
    ...offer.items.map((item) => {
      const row = document.createElement("li");
      row.className = "scope-row";

      const copy = document.createElement("span");
      const name = document.createElement("strong");
      name.textContent = item.name;
      const detail = document.createElement("small");
      detail.textContent = item.detail;
      copy.append(name, detail);

      const amount = document.createElement("b");
      amount.textContent = formatter.format(item.amount);
      row.append(copy, amount);
      return row;
    }),
  );

  const negotiableList = select("[data-negotiable-list]");
  negotiableList.replaceChildren(
    ...offer.negotiable.map((term) => {
      const item = document.createElement("li");
      item.textContent = term;
      return item;
    }),
  );
}

let widgetScript;
let widgetHandle;

function widgetIsConfigured() {
  const { endpoint, offerId } = config.widget;
  return (
    endpoint &&
    offerId &&
    !endpoint.includes("YOUR-WIDGET") &&
    !offerId.startsWith("YOUR_")
  );
}

function loadWidgetScript() {
  if (window.LetsHaggle) return Promise.resolve();
  if (widgetScript) return widgetScript;

  widgetScript = new Promise((resolve, reject) => {
    const script = document.createElement("script");
    const endpoint = config.widget.endpoint.replace(/\/+$/, "");
    script.src = `${endpoint}/v1/embed.js`;
    script.dataset.lhAuto = "false";
    script.addEventListener("load", resolve, { once: true });
    script.addEventListener(
      "error",
      () => reject(new Error("The Lets Haggle widget could not be loaded.")),
      { once: true },
    );
    document.head.append(script);
  });

  return widgetScript;
}

async function openHaggle() {
  const button = select("[data-haggle-button]");
  const status = select(".widget-status");

  if (!widgetIsConfigured()) {
    status.hidden = false;
    status.textContent =
      "Add your widget endpoint and offer ID in config.js first.";
    return;
  }

  button.disabled = true;
  button.setAttribute("aria-busy", "true");
  status.hidden = true;

  try {
    await loadWidgetScript();
    if (!window.LetsHaggle) {
      throw new Error("The Lets Haggle API was not found.");
    }
    if (!widgetHandle) {
      widgetHandle = window.LetsHaggle.init({
        endpoint: config.widget.endpoint,
        offerId: config.widget.offerId,
        launcher: false,
      });
    }
    if (!widgetHandle) {
      throw new Error("The configured offer could not be opened.");
    }
    await widgetHandle.open();
  } catch (error) {
    status.hidden = false;
    status.textContent =
      error instanceof Error
        ? error.message
        : "The Lets Haggle widget could not be opened.";
  } finally {
    button.disabled = false;
    button.removeAttribute("aria-busy");
  }
}

renderPage();
select("[data-haggle-button]").addEventListener("click", openHaggle);
