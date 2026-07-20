const config = window.NORTHLINE_DEMO;
const money = new Intl.NumberFormat("en-GB", {
  style: "currency",
  currency: "GBP",
  maximumFractionDigits: 0,
});

let selected;
let widget;
let widgetScript;

const elements = {
  list: document.querySelector("#programme-list"),
  name: document.querySelector("#selected-name"),
  description: document.querySelector("#selected-description"),
  cadence: document.querySelector("#selected-cadence"),
  items: document.querySelector("#selected-items"),
  total: document.querySelector("#selected-total"),
  totalNote: document.querySelector("#selected-total-note"),
  haggle: document.querySelector("[data-haggle]"),
  status: document.querySelector("[data-widget-status]"),
};

function offerTotal(offer) {
  return offer.items
    .filter((item) => item.required)
    .reduce((total, item) => total + item.unitAmount, 0);
}

function loadWidget() {
  if (window.LetsHaggle) return Promise.resolve();
  if (widgetScript) return widgetScript;

  widgetScript = new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = `${config.endpoint.replace(/\/+$/, "")}/v1/embed.js`;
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

function manifestRow(item, optional) {
  const row = document.createElement("div");
  row.className = `manifest__row${optional ? " manifest__row--optional" : ""}`;

  const marker = document.createElement("span");
  marker.className = "manifest__marker";
  marker.setAttribute("aria-hidden", "true");
  marker.textContent = optional ? "+" : "✓";

  const copy = document.createElement("div");
  copy.className = "manifest__copy";
  const name = document.createElement("strong");
  name.textContent = item.name;
  const status = document.createElement("span");
  status.className = "manifest__status";
  status.textContent = optional ? "Not included" : "Included";
  const detail = document.createElement("small");
  detail.textContent = item.description;
  copy.append(name, status, detail);

  const price = document.createElement("div");
  price.className = "manifest__price";
  const value = document.createElement("strong");
  value.textContent = `${optional ? "+" : ""}${money.format(item.unitAmount / 100)}`;
  const qualifier = document.createElement("small");
  qualifier.textContent = optional ? "if added" : "in price";
  price.append(value, qualifier);

  row.append(marker, copy, price);
  return row;
}

function manifestGroup(label, explanation, items, optional) {
  const section = document.createElement("section");
  section.className = `manifest-group${optional ? " manifest-group--optional" : ""}`;
  const header = document.createElement("header");
  const heading = document.createElement("strong");
  heading.textContent = label;
  const copy = document.createElement("span");
  copy.textContent = explanation;
  header.append(heading, copy);
  section.append(header, ...items.map((item) => manifestRow(item, optional)));
  return section;
}

function renderItems(offer) {
  const included = offer.items.filter((item) => item.required);
  const optional = offer.items.filter((item) => !item.required);
  const total = offerTotal(offer);
  const groups = [
    manifestGroup(
      "Included in the starting price",
      `${included.length} ${included.length === 1 ? "item" : "items"}`,
      included,
      false,
    ),
  ];

  if (optional.length) {
    groups.push(
      manifestGroup(
        "Optional extras",
        `Not included in ${money.format(total / 100)}`,
        optional,
        true,
      ),
    );
  }

  elements.items.replaceChildren(...groups);
  elements.totalNote.textContent = `${included.length} ${
    included.length === 1 ? "item is" : "items are"
  } included. ${optional.length} ${
    optional.length === 1 ? "extra is" : "extras are"
  } not included.`;
}

function selectProgramme(offer) {
  selected = offer;
  for (const option of elements.list.querySelectorAll("[role=radio]")) {
    option.setAttribute(
      "aria-checked",
      String(option.dataset.offerId === offer.offerId),
    );
  }
  elements.name.textContent = offer.name;
  elements.description.textContent = offer.description;
  elements.cadence.textContent = offer.cadence;
  elements.total.textContent = money.format(offerTotal(offer) / 100);
  elements.status.hidden = true;
  renderItems(offer);
  widget?.destroy();
  widget = undefined;
}

function renderProgrammes(offers) {
  elements.list.replaceChildren(
    ...offers.map((offer, index) => {
      const option = document.createElement("button");
      option.type = "button";
      option.className = "programme-option";
      option.setAttribute("role", "radio");
      option.setAttribute("aria-checked", String(index === offers.length - 1));
      option.dataset.offerId = offer.offerId;

      const mark = document.createElement("span");
      mark.className = "programme-option__mark";
      mark.setAttribute("aria-hidden", "true");
      const copy = document.createElement("span");
      const name = document.createElement("strong");
      name.textContent = offer.name;
      const detail = document.createElement("small");
      detail.textContent = offer.shortDescription;
      copy.append(name, detail);
      const price = document.createElement("span");
      price.className = "programme-option__price";
      const from = document.createElement("span");
      from.textContent = "From";
      const amount = document.createElement("b");
      amount.textContent = money.format(offerTotal(offer) / 100);
      price.append(from, amount);
      option.append(mark, copy, price);
      option.addEventListener("click", () => selectProgramme(offer));
      return option;
    }),
  );

  selectProgramme(offers.at(-1));
  elements.haggle.disabled = false;
}

async function openSelected() {
  if (!selected) return;
  if (selected.offerId.startsWith("YOUR_")) {
    elements.status.hidden = false;
    elements.status.textContent = `Add the ${selected.name} Offer ID in config.js first.`;
    return;
  }

  elements.haggle.disabled = true;
  elements.haggle.setAttribute("aria-busy", "true");
  elements.status.hidden = true;

  try {
    await loadWidget();
    if (!window.LetsHaggle) {
      throw new Error("The Lets Haggle API was not found.");
    }
    widget ??= window.LetsHaggle.init({
      endpoint: config.endpoint,
      offerId: selected.offerId,
      launcher: false,
    });
    if (!widget) throw new Error("The selected offer could not be opened.");
    await widget.open();
  } catch (error) {
    elements.status.hidden = false;
    elements.status.textContent =
      error instanceof Error
        ? error.message
        : "The Lets Haggle widget could not be opened.";
  } finally {
    elements.haggle.disabled = false;
    elements.haggle.removeAttribute("aria-busy");
  }
}

elements.haggle.addEventListener("click", openSelected);
renderProgrammes(config.offers);
