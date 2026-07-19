import type { ProposalItem, PublicOfferItem } from "../contracts";

export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return node;
}

export function money(amount: number, currency: string): string {
  return new Intl.NumberFormat(undefined, {
    style: "currency",
    currency: currency.toUpperCase(),
  }).format(amount / 100);
}

export function titleCase(value: string): string {
  return value
    .replace(/_/g, " ")
    .replace(/^./, (letter) => letter.toUpperCase());
}

export function button(
  label: string,
  kind?: "primary" | "danger",
): HTMLButtonElement {
  const node = el("button", "lh-button");
  node.type = "button";
  node.textContent = label;
  if (kind) node.dataset.kind = kind;
  return node;
}

export function notice(message: string, attention = false): HTMLElement {
  const node = el("div", "lh-notice");
  node.textContent = message;
  if (attention) node.dataset.tone = "attention";
  return node;
}

export function itemList(
  items: ProposalItem[] | PublicOfferItem[],
  currency: string,
): HTMLElement {
  const list = el("div", "lh-items");
  for (const item of items) {
    const addOn = "customer_can_remove" in item && item.quantity === 0;
    const row = el("div", "lh-item");
    row.dataset.kind = addOn ? "addon" : "included";
    const copy = el("div");
    const name = el("strong");
    name.textContent = item.name;
    copy.append(name);
    if (item.description) {
      const description = el("small");
      description.textContent = item.description;
      copy.append(description);
    }
    const value = el("div", "lh-item-value");
    value.textContent = `${addOn ? "+" : ""}${money(
      item.unit_amount * (addOn ? 1 : item.quantity),
      currency,
    )}`;
    if (!addOn && item.quantity > 1) {
      const detail = el("small");
      detail.textContent = `${item.quantity} × ${money(
        item.unit_amount,
        currency,
      )}`;
      value.append(detail);
    }
    row.append(copy, value);
    list.append(row);
  }
  return list;
}

export function loadFont(): void {
  try {
    const source = new URL("./fonts/jetbrains-mono.woff2", import.meta.url)
      .href;
    const face = new FontFace(
      "JetBrains Mono",
      `url('${source}') format('woff2')`,
      {
        weight: "100 800",
        display: "swap",
      },
    );
    void face.load().then((loaded) => document.fonts.add(loaded));
  } catch {
    return;
  }
}
