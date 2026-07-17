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
  haggle: document.querySelector("#haggle"),
  listed: document.querySelector("#listed"),
  status: document.querySelector("#demo-status"),
  ownerCount: document.querySelector("#owner-count"),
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

function renderItems(items) {
  elements.items.replaceChildren(
    ...items.map((item) => {
      const row = document.createElement("div");
      row.className = "manifest__row";
      const copy = document.createElement("div");
      const name = document.createElement("strong");
      name.textContent = item.name;
      const detail = document.createElement("small");
      detail.textContent = item.description;
      copy.append(name, detail);
      const price = document.createElement("span");
      price.textContent = money.format(item.unit_amount / 100);
      row.append(copy, price);
      return row;
    }),
  );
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
  elements.listed.textContent = `Review at ${money.format(offer.total / 100)}`;
  renderItems(offer.items);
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
      price.textContent = money.format(offer.total / 100);
      option.append(mark, copy, price);
      option.addEventListener("click", () => selectProgramme(offer));
      return option;
    }),
  );
  selectProgramme(offers.at(-1));
  elements.haggle.disabled = false;
  elements.listed.disabled = false;
}

async function openSelected() {
  if (!selected) return;
  elements.haggle.disabled = true;
  elements.listed.disabled = true;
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
    elements.listed.disabled = false;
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
  elements.status.textContent = "Ready · no secrets";
  elements.ownerCount.textContent = String(state.owner_turn_count ?? 0);
  renderProgrammes(state.offers);
}

elements.haggle.addEventListener("click", openSelected);
elements.listed.addEventListener("click", openSelected);
elements.newRun.addEventListener("click", () => {
  widget?.destroy();
  widget = undefined;
  sessionStorage.clear();
  elements.status.textContent = "Fresh customer seat ready";
  window.setTimeout(
    () => (elements.status.textContent = "Ready · no secrets"),
    1400,
  );
});

loadState().catch((error) => {
  elements.status.textContent = error.message;
  window.setTimeout(loadState, 800);
});
