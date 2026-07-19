const endpoint = "http://localhost:8788";
const money = new Intl.NumberFormat("en-GB", {
  style: "currency",
  currency: "GBP",
  maximumFractionDigits: 0,
});

let state;
let selected;
let widget;
let embedReady;

const elements = {
  list: document.querySelector("#programme-list"),
  name: document.querySelector("#selected-name"),
  description: document.querySelector("#selected-description"),
  cadence: document.querySelector("#selected-cadence"),
  items: document.querySelector("#selected-items"),
  total: document.querySelector("#selected-total"),
  totalNote: document.querySelector("#selected-total-note"),
  haggle: document.querySelector("#haggle"),
  status: document.querySelector("#demo-status"),
  newRun: document.querySelector("#new-run"),
};

function loadEmbed() {
  if (embedReady) return embedReady;
  embedReady = new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = `${endpoint}/v1/embed.js`;
    script.dataset.lhAuto = "false";
    script.defer = true;
    script.addEventListener("load", resolve, { once: true });
    script.addEventListener("error", reject, { once: true });
    document.head.append(script);
  });
  return embedReady;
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
  value.textContent = `${optional ? "+" : ""}${money.format(
    item.unit_amount / 100,
  )}`;
  const qualifier = document.createElement("small");
  qualifier.textContent = optional ? "if added" : "in price";
  price.append(value, qualifier);
  row.append(marker, copy, price);
  return row;
}

function manifestGroup(label, explanation, items, optional) {
  const section = document.createElement("section");
  section.className = `manifest-group${
    optional ? " manifest-group--optional" : ""
  }`;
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
  const included = offer.items.filter((item) => item.required !== false);
  const optional = offer.items.filter((item) => item.required === false);
  const groups = [
    manifestGroup(
      "Included in the starting price",
      `${included.length} ${included.length === 1 ? "item" : "items"}`,
      included,
      false,
    ),
  ];
  if (optional.length)
    groups.push(
      manifestGroup(
        "Optional extras",
        `Not included in ${money.format(offer.total / 100)}`,
        optional,
        true,
      ),
    );
  elements.items.replaceChildren(...groups);
  elements.totalNote.textContent = optional.length
    ? `${included.length} ${
        included.length === 1 ? "item is" : "items are"
      } included. ${optional.length} ${
        optional.length === 1 ? "extra is" : "extras are"
      } not included.`
    : `${included.length} ${
        included.length === 1 ? "item is" : "items are"
      } included.`;
}

function selectProgramme(offer) {
  selected = offer;
  for (const option of elements.list.querySelectorAll("[role=radio]")) {
    option.setAttribute(
      "aria-checked",
      String(option.dataset.offerId === offer.offer_id),
    );
  }
  elements.name.textContent = offer.name;
  elements.description.textContent = offer.description;
  elements.cadence.textContent = offer.cadence;
  elements.total.textContent = money.format(offer.total / 100);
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
      option.dataset.offerId = offer.offer_id;

      const mark = document.createElement("span");
      mark.className = "programme-option__mark";
      mark.setAttribute("aria-hidden", "true");
      const copy = document.createElement("span");
      const name = document.createElement("strong");
      name.textContent = offer.name;
      const detail = document.createElement("small");
      detail.textContent = offer.short_description;
      copy.append(name, detail);
      const price = document.createElement("span");
      price.className = "programme-option__price";
      const from = document.createElement("span");
      from.textContent = "From";
      const amount = document.createElement("b");
      amount.textContent = money.format(offer.total / 100);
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
  elements.haggle.disabled = true;
  try {
    await loadEmbed();
    if (!widget) {
      widget = window.LetsHaggle.init({
        offerId: selected.offer_id,
        endpoint,
        launcher: false,
      });
    }
    await widget.open();
  } finally {
    elements.haggle.disabled = false;
  }
}

async function loadState() {
  const response = await fetch("/api/state", { cache: "no-store" });
  if (!response.ok) throw new Error("Demo seed is not ready");
  state = await response.json();
  if (!state.ready || !state.offers?.length) {
    elements.status.textContent = "Preparing deterministic data";
    window.setTimeout(loadState, 500);
    return;
  }
  elements.status.textContent = "Ready";
  renderProgrammes(state.offers);
}

elements.haggle.addEventListener("click", openSelected);
elements.newRun.addEventListener("click", () => {
  widget?.destroy();
  widget = undefined;
  sessionStorage.clear();
  elements.status.textContent = "Customer reset";
  window.setTimeout(() => (elements.status.textContent = "Ready"), 1400);
});

loadState().catch((error) => {
  elements.status.textContent = error.message;
  window.setTimeout(loadState, 800);
});
