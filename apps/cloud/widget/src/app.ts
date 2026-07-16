import {
  ROOT_VARS,
  type MountOptions,
  type PublicOffer,
  type PublicOfferItem,
  type ResumeEntry,
  type WidgetApi,
} from "./config";
import { createTurnstileGate } from "./turnstile";

type Role = "customer" | "owner";
type Lifecycle = "active" | "agreed" | "declined" | "expired";

interface ProposalItem {
  item_id: string;
  name: string;
  description?: string;
  quantity: number;
  unit_amount: number;
  required: boolean;
}

interface Proposal {
  proposal_version: number;
  proposer: Role;
  currency: string;
  items: ProposalItem[];
  total: number;
  note?: string;
  terms_version: string;
  terms_hash: string;
  created_at: string;
}

interface AllowedActions {
  make_counterproposal: boolean;
  accept_proposal: boolean;
  decline: boolean;
  close: boolean;
}

interface CustomerSession {
  session_id: string;
  session_version: number;
  merchant_display_name: string;
  offer_name: string;
  customer_contact_display: string;
  contact_address_status: "unverified";
  lifecycle: Lifecycle;
  turn?: Role;
  current_proposal: Proposal;
  offer_items: PublicOfferItem[];
  proposal_ledger: Proposal[];
  allowed_actions: AllowedActions;
  agreement?: {
    agreement_id: string;
    proposal: Proposal;
    accepted_by: Role;
    accepted_at: string;
    terms_hash: string;
  };
  checkout?: {
    mode: "stripe_hosted" | "merchant_managed";
    status: "preparing" | "ready" | "attention";
    checkout_url?: string;
    reason_code?: string;
  };
  customer_notification_status: "pending" | "accepted" | "attention";
  session_deadline: string;
  response_expectation_hours: number;
}

interface DraftItem {
  offer: PublicOfferItem;
  included: boolean;
  quantity: number;
  unitAmount: number;
}

const CSS =
  ROOT_VARS +
  `.lh-backdrop{position:fixed;inset:0;background:rgba(20,24,31,.5);opacity:0;
pointer-events:none;transition:opacity .16s ease}.lh-backdrop[data-open="true"]{opacity:1;pointer-events:auto}
.lh-panel{position:fixed;left:50%;top:50%;width:min(920px,calc(100vw - 32px));
max-height:calc(100vh - 32px);transform:translate(-50%,calc(-50% + 8px));opacity:0;
pointer-events:none;display:flex;flex-direction:column;overflow:hidden;background:var(--lh-surface);
color:var(--lh-text);border:1px solid var(--lh-border);border-radius:var(--lh-radius);
box-shadow:0 24px 80px rgba(20,24,31,.26);font-family:var(--lh-font);font-size:14px;
line-height:1.5;transition:opacity .16s ease,transform .16s ease}
.lh-panel[data-open="true"]{opacity:1;pointer-events:auto;transform:translate(-50%,-50%)}
.lh-panel *{box-sizing:border-box}.lh-header{display:flex;align-items:center;justify-content:space-between;
gap:16px;padding:12px 16px;border-bottom:1px solid var(--lh-border)}
.lh-brand{display:flex;align-items:center;gap:10px;min-width:0}.lh-mark{width:28px;height:14px;
background:linear-gradient(90deg,var(--lh-primary) 0 38%,transparent 38% 46%,var(--lh-text) 46% 54%,
transparent 54% 62%,var(--lh-secondary) 62% 100%)}.lh-brand strong{display:block;font-size:13px}
.lh-brand span{display:block;color:var(--lh-muted);font-size:11px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lh-close{all:unset;cursor:pointer;display:grid;place-items:center;width:36px;height:36px;
border:1px solid var(--lh-border);border-radius:var(--lh-radius);font-size:20px;color:var(--lh-muted)}
.lh-close:hover{background:var(--lh-surface-2);color:var(--lh-text)}
.lh-body{overflow:auto;padding:20px}.lh-kicker{margin:0 0 4px;color:var(--lh-primary);font-size:10px;
font-weight:700;letter-spacing:.14em;text-transform:uppercase}.lh-heading{margin:0;font-size:clamp(20px,3vw,28px);
letter-spacing:-.05em;line-height:1.15}.lh-lede{max-width:650px;margin:8px 0 0;color:var(--lh-muted)}
.lh-summary{display:flex;align-items:flex-end;justify-content:space-between;gap:20px;margin:18px 0 14px;
padding:14px 16px;border:1px solid var(--lh-border);background:var(--lh-surface-2)}
.lh-summary span{display:block;color:var(--lh-muted);font-size:10px;letter-spacing:.1em;text-transform:uppercase}
.lh-total{font-size:28px;line-height:1;font-weight:700;letter-spacing:-.06em;font-variant-numeric:tabular-nums}
.lh-badge{padding:4px 7px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);font-size:10px;
font-weight:700;letter-spacing:.08em;text-transform:uppercase}.lh-badge[data-tone="green"]{color:var(--lh-success);
border-color:color-mix(in oklab,var(--lh-success) 40%,var(--lh-border))}.lh-badge[data-tone="brass"]{color:var(--lh-secondary)}
.lh-items{border:1px solid var(--lh-border)}.lh-item{display:grid;grid-template-columns:minmax(0,1fr) auto;
gap:12px;padding:12px 14px;border-bottom:1px solid var(--lh-border)}.lh-item:last-child{border-bottom:0}
.lh-item strong{display:block}.lh-item small{display:block;margin-top:2px;color:var(--lh-muted)}
.lh-item-value{text-align:right;font-variant-numeric:tabular-nums}.lh-item-value small{white-space:nowrap}
.lh-entry{display:grid;grid-template-columns:minmax(0,1.3fr) minmax(280px,.7fr);gap:16px;margin-top:16px}
.lh-card{padding:16px;border:1px solid var(--lh-border);background:var(--lh-surface)}.lh-card h2{margin:0 0 6px;font-size:14px}
.lh-card p{margin:0 0 12px;color:var(--lh-muted);font-size:12px}.lh-label{display:block;margin-bottom:5px;
font-size:11px;font-weight:700}.lh-input{width:100%;min-height:42px;border:1px solid var(--lh-border);
border-radius:var(--lh-radius);padding:9px 10px;background:var(--lh-surface);color:var(--lh-text);font:inherit;outline:0}
.lh-input:focus{border-color:var(--lh-primary);box-shadow:0 0 0 2px color-mix(in oklab,var(--lh-primary) 18%,transparent)}
.lh-button{all:unset;box-sizing:border-box;cursor:pointer;display:inline-flex;align-items:center;justify-content:center;
min-height:40px;padding:8px 14px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);font-weight:700;font-size:12px}
.lh-button:hover{background:var(--lh-surface-2)}.lh-button[data-kind="primary"]{background:var(--lh-primary);border-color:var(--lh-primary);
color:var(--lh-on-primary)}.lh-button[data-kind="primary"]:hover{filter:brightness(1.06)}.lh-button[data-kind="danger"]{color:#9b3e32}
.lh-button:disabled{cursor:wait;opacity:.55}.lh-submit{width:100%;margin-top:10px}.lh-verification{display:flex;justify-content:center;overflow:hidden}
.lh-notice{margin-top:10px;padding:9px 10px;border:1px solid var(--lh-border);background:var(--lh-surface-2);font-size:12px}
.lh-notice[data-tone="attention"]{border-color:color-mix(in oklab,#9b3e32 35%,var(--lh-border));color:#7e352c}
.lh-session-head{display:flex;align-items:flex-start;justify-content:space-between;gap:16px;margin-bottom:14px}
.lh-spine{display:grid;grid-template-columns:minmax(0,1fr) 48px minmax(0,1fr);border:1px solid var(--lh-border)}
.lh-tray{padding:16px;background:color-mix(in oklab,var(--lh-primary) 7%,transparent)}.lh-tray:last-child{background:color-mix(in oklab,var(--lh-secondary) 8%,transparent)}
.lh-tray-label{display:flex;align-items:center;justify-content:space-between;gap:8px;padding-bottom:9px;border-bottom:1px solid var(--lh-border);
font-size:10px;font-weight:700;letter-spacing:.1em;text-transform:uppercase}.lh-tray-total{margin:12px 0 8px;font-size:24px;font-weight:700;letter-spacing:-.05em}
.lh-tray-row{display:flex;justify-content:space-between;gap:12px;padding:7px 0;border-top:1px solid color-mix(in oklab,var(--lh-border) 65%,transparent);font-size:11px}
.lh-center{display:grid;grid-template-rows:1fr auto 1fr;place-items:center;background:var(--lh-text);color:var(--lh-surface)}
.lh-center span{width:1px;height:100%;background:color-mix(in oklab,var(--lh-surface) 30%,transparent)}.lh-center b{display:grid;place-items:center;width:28px;height:28px;border:1px solid color-mix(in oklab,var(--lh-surface) 38%,transparent);border-radius:50%;font-size:11px}
.lh-handoff{display:grid;grid-template-columns:minmax(0,1fr) auto;align-items:center;gap:16px;margin-top:14px;padding:16px;border:1px solid color-mix(in oklab,var(--lh-success) 34%,var(--lh-border));background:color-mix(in oklab,var(--lh-success) 6%,var(--lh-surface))}
.lh-handoff-label{margin:0 0 5px;color:var(--lh-success);font-size:10px;font-weight:700;letter-spacing:.14em;text-transform:uppercase}.lh-handoff h2{margin:0;font-size:14px}.lh-handoff p{margin:6px 0 0;color:var(--lh-muted);font-size:11px}.lh-handoff code{display:block;margin-top:8px;color:var(--lh-muted);font-size:10px;overflow-wrap:anywhere}
.lh-actions{display:flex;justify-content:flex-end;gap:8px;flex-wrap:wrap;margin-top:14px}.lh-actions .lh-button[data-kind="primary"]{min-width:170px}
.lh-draft{margin-top:14px;padding:16px;border:1px solid var(--lh-border);background:var(--lh-surface-2)}.lh-draft h2{margin:0 0 3px;font-size:14px}.lh-draft>p{margin:0 0 12px;color:var(--lh-muted);font-size:11px}
.lh-draft-row{display:grid;grid-template-columns:28px minmax(0,1fr) 90px 120px;align-items:center;gap:9px;padding:9px 0;border-top:1px solid var(--lh-border)}
.lh-draft-row strong,.lh-draft-row small{display:block}.lh-draft-row small{margin-top:2px;color:var(--lh-muted);font-size:10px}
.lh-check{width:18px;height:18px;accent-color:var(--lh-primary)}.lh-number{width:100%;min-height:36px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);padding:6px 7px;background:var(--lh-surface);color:var(--lh-text);font:inherit;font-variant-numeric:tabular-nums}
.lh-history{margin-top:14px;border-top:1px solid var(--lh-border)}.lh-history summary{cursor:pointer;padding:11px 0;color:var(--lh-muted);font-size:11px}
.lh-history ol{margin:0;padding:0;list-style:none}.lh-history li{display:flex;justify-content:space-between;gap:12px;padding:8px 0;border-top:1px solid var(--lh-border);font-size:11px}
.lh-footer{display:flex;justify-content:space-between;gap:12px;padding:8px 16px;border-top:1px solid var(--lh-border);color:var(--lh-muted);font-size:10px}.lh-footer a{color:var(--lh-primary)}
.lh-button:active{transform:scale(.97)}.lh-button:focus-visible,.lh-close:focus-visible,.lh-input:focus-visible,.lh-number:focus-visible{outline:2px solid var(--lh-primary);outline-offset:2px}
:host([data-lh-scheme="dark"]){--lh-surface:#1b1d1b;--lh-surface-2:#242723;--lh-text:#f0ebdf;--lh-muted:rgba(240,235,223,.62);--lh-border:#343831;--lh-primary:#6ca2b7;--lh-on-primary:#131615;--lh-secondary:#c09a58;--lh-success:#6f9a78}
@media(max-width:700px){.lh-panel{inset:8px;width:auto;max-height:none;transform:translateY(8px)}.lh-panel[data-open="true"]{transform:none}.lh-body{padding:14px}.lh-entry{grid-template-columns:1fr}.lh-spine{grid-template-columns:1fr;grid-template-rows:auto 40px auto}.lh-center{grid-template-rows:none;grid-template-columns:1fr auto 1fr}.lh-center span{width:100%;height:1px}.lh-handoff{grid-template-columns:1fr}.lh-handoff .lh-button{width:100%}.lh-draft-row{grid-template-columns:26px minmax(0,1fr) 72px}.lh-draft-row .lh-amount{grid-column:2/4}.lh-session-head{display:block}.lh-session-head .lh-badge{display:inline-block;margin-top:8px}}
@media(prefers-reduced-motion:reduce){.lh-panel,.lh-backdrop{transition:none}}`;

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return node;
}

function money(amount: number, currency: string): string {
  return new Intl.NumberFormat(undefined, {
    style: "currency",
    currency: currency.toUpperCase(),
  }).format(amount / 100);
}

function titleCase(value: string): string {
  return value
    .replace(/_/g, " ")
    .replace(/^./, (letter) => letter.toUpperCase());
}

function button(label: string, kind?: "primary" | "danger"): HTMLButtonElement {
  const node = el("button", "lh-button");
  node.type = "button";
  node.textContent = label;
  if (kind) node.dataset.kind = kind;
  return node;
}

function itemList(
  items: ProposalItem[] | PublicOfferItem[],
  currency: string,
): HTMLElement {
  const list = el("div", "lh-items");
  for (const item of items) {
    const row = el("div", "lh-item");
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
    value.textContent = money(item.unit_amount * item.quantity, currency);
    const detail = el("small");
    detail.textContent = `${item.quantity} × ${money(item.unit_amount, currency)}`;
    value.append(detail);
    row.append(copy, value);
    list.append(row);
  }
  return list;
}

function loadFont(): void {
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

export function mount(opts: MountOptions): WidgetApi {
  loadFont();
  const style = el("style");
  style.textContent = CSS;
  const backdrop = el("div", "lh-backdrop");
  const panel = el("section", "lh-panel");
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-modal", "true");
  panel.setAttribute("aria-label", "Lets Haggle offer");
  const header = el("header", "lh-header");
  const brand = el("div", "lh-brand");
  const mark = el("span", "lh-mark");
  const brandCopy = el("div");
  const brandName = el("strong");
  brandName.textContent = "Lets Haggle";
  const merchant = el("span");
  merchant.textContent =
    opts.config.offer?.merchant_display_name ?? "Offer desk";
  brandCopy.append(brandName, merchant);
  brand.append(mark, brandCopy);
  const close = el("button", "lh-close");
  close.type = "button";
  close.setAttribute("aria-label", "Close offer");
  close.textContent = "×";
  header.append(brand, close);
  const body = el("main", "lh-body");
  const footer = el("footer", "lh-footer");
  const powered = el("span");
  powered.textContent = "Powered by Lets Haggle";
  const security = el("span");
  security.textContent = "Customer contact details are supplied, not verified";
  footer.append(powered, security);
  panel.append(header, body, footer);
  opts.root.append(style, backdrop, panel);

  const offer = opts.config.offer;
  const grant = opts.config.grant;
  let open = false;
  let session: CustomerSession | null = null;
  let entry: ResumeEntry | null = opts.resumeEntry ?? null;
  let socket: WebSocket | null = null;
  let reconnectTimer: number | null = null;
  let draft: DraftItem[] = [];

  const replace = (node: HTMLElement) => body.replaceChildren(node);
  const notice = (message: string, attention = false) => {
    const node = el("div", "lh-notice");
    node.textContent = message;
    if (attention) node.dataset.tone = "attention";
    return node;
  };

  const renderUnavailable = () => {
    const card = el("section", "lh-card");
    const heading = el("h2");
    heading.textContent = "This offer is not available right now";
    const copy = el("p");
    copy.textContent = "Ask the merchant for an updated offer link.";
    card.append(heading, copy);
    replace(card);
  };

  const renderEntry = () => {
    if (!offer || !grant) return renderUnavailable();
    const page = el("div");
    const kicker = el("p", "lh-kicker");
    kicker.textContent = offer.merchant_display_name;
    const heading = el("h1", "lh-heading");
    heading.textContent = offer.name;
    const lede = el("p", "lh-lede");
    lede.textContent =
      "Review the complete package. Accept it as shown or open a private negotiation with the offer owner.";
    const summary = el("div", "lh-summary");
    const totalCopy = el("div");
    const totalLabel = el("span");
    totalLabel.textContent = "Owner baseline";
    const total = el("strong", "lh-total");
    total.textContent = money(offer.baseline_total, offer.currency);
    totalCopy.append(totalLabel, total);
    const badge = el("span", "lh-badge");
    badge.dataset.tone = "green";
    badge.textContent = "Ready to negotiate";
    summary.append(totalCopy, badge);
    page.append(
      kicker,
      heading,
      lede,
      summary,
      itemList(offer.items, offer.currency),
    );

    const entryGrid = el("div", "lh-entry");
    const termsCard = el("section", "lh-card");
    const termsHeading = el("h2");
    termsHeading.textContent = "What happens next";
    const termsCopy = el("p");
    termsCopy.textContent = `The owner usually replies within ${offer.response_expectation_hours} hours. Every turn is a complete proposal, so there is one clear version to accept.`;
    const termsLink = el("a");
    termsLink.href = offer.terms_url;
    termsLink.target = "_blank";
    termsLink.rel = "noopener noreferrer";
    termsLink.textContent = `Terms ${offer.terms_version}`;
    termsCard.append(termsHeading, termsCopy, termsLink);

    const form = el("form", "lh-card");
    const formHeading = el("h2");
    formHeading.textContent = "Start a private haggle";
    const formCopy = el("p");
    formCopy.textContent =
      "We use your email to send a single-use return link. It is contact information, not proof of identity.";
    const label = el("label", "lh-label");
    label.htmlFor = "lh-email";
    label.textContent = "Contact email";
    const email = el("input", "lh-input");
    email.id = "lh-email";
    email.type = "email";
    email.autocomplete = "email";
    email.required = true;
    email.placeholder = "you@company.com";
    const verification = el("div", "lh-verification");
    const submit = button("Open negotiation", "primary");
    submit.type = "submit";
    submit.classList.add("lh-submit");
    form.append(formHeading, formCopy, label, email, verification, submit);
    const sitekey = opts.config.turnstile?.sitekey;
    const gate = sitekey
      ? createTurnstileGate(verification, sitekey, "haggle-session")
      : null;
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      if (!gate || submit.disabled) return;
      submit.disabled = true;
      submit.textContent = "Confirming…";
      const controller = new AbortController();
      void gate
        .token(controller.signal)
        .then(async (token) => {
          const response = await fetch(`${opts.endpoint}/v1/haggles`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ grant, email: email.value, token }),
          });
          const result = (await response
            .json()
            .catch(() => ({}))) as ResumeEntry & {
            message?: string;
          };
          if (!response.ok)
            throw new Error(
              result.message ?? "The negotiation could not be opened",
            );
          entry = result;
          replace(
            notice(
              "Your negotiation is opening. Keep this window available for the first proposal.",
            ),
          );
          await loadSession(true);
        })
        .catch((reason: unknown) => {
          gate.reset();
          const message =
            reason instanceof Error ? reason.message : "Please try again";
          form.append(notice(message, true));
          submit.disabled = false;
          submit.textContent = "Open negotiation";
        });
    });
    entryGrid.append(termsCard, form);
    page.append(entryGrid);
    replace(page);
    if (window.matchMedia("(min-width: 701px)").matches)
      window.setTimeout(() => email.focus(), 0);
  };

  const tray = (label: string, proposal?: Proposal) => {
    const node = el("section", "lh-tray");
    const heading = el("div", "lh-tray-label");
    const name = el("span");
    name.textContent = label;
    const version = el("span");
    version.textContent = proposal
      ? `v${proposal.proposal_version}`
      : "No proposal yet";
    heading.append(name, version);
    node.append(heading);
    if (!proposal) return node;
    const total = el("div", "lh-tray-total");
    total.textContent = money(proposal.total, proposal.currency);
    node.append(total);
    for (const item of proposal.items) {
      const row = el("div", "lh-tray-row");
      const itemName = el("span");
      itemName.textContent = item.name;
      const value = el("span");
      value.textContent = `${item.quantity} × ${money(item.unit_amount, proposal.currency)}`;
      row.append(itemName, value);
      node.append(row);
    }
    return node;
  };

  const resetDraft = () => {
    if (!session) return;
    const current = new Map(
      session.current_proposal.items.map((item) => [item.item_id, item]),
    );
    draft = session.offer_items.map((item) => ({
      offer: item,
      included: current.has(item.item_id),
      quantity: current.get(item.item_id)?.quantity ?? item.quantity,
      unitAmount: current.get(item.item_id)?.unit_amount ?? item.unit_amount,
    }));
  };

  const command = async (payload: unknown) => {
    if (!entry) return;
    const response = await fetch(
      `${opts.endpoint}/v1/haggles/${encodeURIComponent(entry.session_id)}/command`,
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Authorization: `Bearer ${entry.participant_token}`,
        },
        body: JSON.stringify(payload),
      },
    );
    const result = (await response
      .json()
      .catch(() => ({}))) as CustomerSession & {
      message?: string;
    };
    if (!response.ok)
      throw new Error(
        result.message ?? "The haggle changed. Reload and try again",
      );
    session = result;
    resetDraft();
    renderSession();
  };

  const renderDraft = () => {
    if (!session) return el("div");
    const section = el("section", "lh-draft");
    const heading = el("h2");
    heading.textContent = "Build your complete counteroffer";
    const copy = el("p");
    copy.textContent =
      "Only fields made available by the owner can be changed. Your counter replaces the current proposal.";
    section.append(heading, copy);
    for (const item of draft) {
      const row = el("div", "lh-draft-row");
      const included = el("input", "lh-check");
      included.type = "checkbox";
      included.checked = item.included;
      included.disabled =
        item.offer.required || !item.offer.customer_can_remove;
      included.setAttribute("aria-label", `Include ${item.offer.name}`);
      included.addEventListener(
        "change",
        () => (item.included = included.checked),
      );
      const name = el("div");
      const strong = el("strong");
      strong.textContent = item.offer.name;
      const detail = el("small");
      detail.textContent = item.offer.required ? "Required" : "Optional";
      name.append(strong, detail);
      const quantity = el("input", "lh-number");
      quantity.type = "number";
      quantity.min = "1";
      quantity.step = "1";
      quantity.value = String(item.quantity);
      quantity.disabled = !item.offer.customer_can_change_quantity;
      quantity.setAttribute("aria-label", `${item.offer.name} quantity`);
      quantity.addEventListener(
        "change",
        () => (item.quantity = Math.max(1, Number(quantity.value) || 1)),
      );
      const amount = el("input", "lh-number lh-amount");
      amount.type = "number";
      amount.min = "0";
      amount.step = "0.01";
      amount.value = (item.unitAmount / 100).toFixed(2);
      amount.disabled = !item.offer.customer_can_suggest_unit_amount;
      amount.setAttribute("aria-label", `${item.offer.name} unit amount`);
      amount.addEventListener(
        "change",
        () =>
          (item.unitAmount = Math.max(
            0,
            Math.round((Number(amount.value) || 0) * 100),
          )),
      );
      row.append(included, name, quantity, amount);
      section.append(row);
    }
    const actions = el("div", "lh-actions");
    const send = button("Send complete counteroffer", "primary");
    send.addEventListener("click", () => {
      send.disabled = true;
      void command({
        type: "MakeCounterProposal",
        payload: {
          organisation_id: "",
          session_id: session!.session_id,
          command_id: crypto.randomUUID(),
          expected_session_version: session!.session_version,
          based_on_proposal_version: session!.current_proposal.proposal_version,
          proposal: {
            items: draft.map((item) => ({
              item_id: item.offer.item_id,
              included: item.included,
              quantity: item.quantity,
              unit_amount: item.unitAmount,
            })),
            note: null,
          },
        },
      }).catch((reason: unknown) => {
        section.append(
          notice(
            reason instanceof Error
              ? reason.message
              : "Please reload and try again",
            true,
          ),
        );
        send.disabled = false;
      });
    });
    actions.append(send);
    section.append(actions);
    return section;
  };

  const renderSession = () => {
    if (!session) return;
    merchant.textContent = session.merchant_display_name;
    const page = el("div");
    const headingRow = el("div", "lh-session-head");
    const headingCopy = el("div");
    const kicker = el("p", "lh-kicker");
    kicker.textContent = session.merchant_display_name;
    const heading = el("h1", "lh-heading");
    heading.textContent = session.offer_name;
    const lede = el("p", "lh-lede");
    lede.textContent =
      session.lifecycle === "active"
        ? session.turn === "customer"
          ? "Your turn. Accept the current owner proposal or send a complete counteroffer."
          : `Waiting for the owner. They usually respond within ${session.response_expectation_hours} hours.`
        : session.lifecycle === "agreed"
          ? "Both parties accepted one exact proposal. That agreement is now sealed."
          : `This negotiation is ${session.lifecycle}.`;
    headingCopy.append(kicker, heading, lede);
    const badge = el("span", "lh-badge");
    badge.dataset.tone = session.lifecycle === "agreed" ? "green" : "brass";
    badge.textContent =
      session.lifecycle === "active"
        ? session.turn === "customer"
          ? "Your turn"
          : "Owner's turn"
        : titleCase(session.lifecycle);
    headingRow.append(headingCopy, badge);
    page.append(headingRow);

    const ownerProposal = [...session.proposal_ledger]
      .reverse()
      .find((proposal) => proposal.proposer === "owner");
    const customerProposal = [...session.proposal_ledger]
      .reverse()
      .find((proposal) => proposal.proposer === "customer");
    const spine = el("div", "lh-spine");
    const center = el("div", "lh-center");
    center.append(el("span"));
    const glyph = el("b");
    glyph.textContent = session.lifecycle === "agreed" ? "✓" : "↔";
    center.append(glyph, el("span"));
    spine.append(
      tray("Owner proposal", ownerProposal),
      center,
      tray("Your proposal", customerProposal),
    );
    page.append(spine);

    if (session.lifecycle === "agreed" && session.agreement) {
      const handoff = el("section", "lh-handoff");
      const copy = el("div");
      const label = el("p", "lh-handoff-label");
      label.textContent = "Sealed agreement";
      const handoffHeading = el("h2");
      const handoffCopy = el("p");
      const reference = el("code");
      reference.textContent = `${session.agreement.agreement_id} · ${session.agreement.terms_hash.slice(0, 16)}`;
      const checkout = session.checkout;
      if (!checkout || checkout.status === "preparing") {
        handoffHeading.textContent = "Preparing secure Checkout";
        handoffCopy.textContent =
          "The exact accepted package is being prepared on the merchant's Stripe account.";
        const waiting = button("Preparing Checkout", "primary");
        waiting.disabled = true;
        copy.append(label, handoffHeading, handoffCopy, reference);
        handoff.append(copy, waiting);
      } else if (
        checkout.mode === "stripe_hosted" &&
        checkout.status === "ready" &&
        checkout.checkout_url
      ) {
        handoffHeading.textContent = "Continue to merchant Checkout";
        handoffCopy.textContent =
          "Stripe opens in a new page. The merchant manages payment, receipts, and fulfilment.";
        const link = el("a", "lh-button");
        link.dataset.kind = "primary";
        link.href = checkout.checkout_url;
        link.target = "_blank";
        link.rel = "noopener noreferrer";
        link.textContent = `Pay ${money(session.agreement.proposal.total, session.agreement.proposal.currency)}`;
        copy.append(label, handoffHeading, handoffCopy, reference);
        handoff.append(copy, link);
      } else if (checkout.mode === "merchant_managed") {
        handoffHeading.textContent = "The merchant will continue from here";
        handoffCopy.textContent =
          "The sealed agreement is available to the merchant's payment system. Lets Haggle does not track payment.";
        copy.append(label, handoffHeading, handoffCopy, reference);
        handoff.append(copy);
      } else {
        handoffHeading.textContent = "Checkout needs merchant attention";
        handoffCopy.textContent =
          "Your agreement remains sealed. The merchant can repair Checkout or use the agreement in another payment flow.";
        copy.append(label, handoffHeading, handoffCopy, reference);
        handoff.append(copy);
      }
      page.append(handoff);
    }

    if (
      session.allowed_actions.accept_proposal ||
      session.allowed_actions.decline
    ) {
      const actions = el("div", "lh-actions");
      if (session.allowed_actions.decline) {
        const decline = button("Decline", "danger");
        decline.addEventListener("click", () => {
          decline.disabled = true;
          void command({
            type: "DeclineHaggleSession",
            payload: {
              organisation_id: "",
              session_id: session!.session_id,
              command_id: crypto.randomUUID(),
              expected_session_version: session!.session_version,
            },
          }).catch((reason: unknown) => {
            page.append(
              notice(
                reason instanceof Error
                  ? reason.message
                  : "Please reload and try again",
                true,
              ),
            );
            decline.disabled = false;
          });
        });
        actions.append(decline);
      }
      if (session.allowed_actions.accept_proposal) {
        const accept = button(
          `Accept ${money(session.current_proposal.total, session.current_proposal.currency)}`,
          "primary",
        );
        accept.addEventListener("click", () => {
          accept.disabled = true;
          void command({
            type: "AcceptProposal",
            payload: {
              organisation_id: "",
              session_id: session!.session_id,
              command_id: crypto.randomUUID(),
              expected_session_version: session!.session_version,
              proposal_version: session!.current_proposal.proposal_version,
              terms_hash: session!.current_proposal.terms_hash,
            },
          }).catch((reason: unknown) => {
            page.append(
              notice(
                reason instanceof Error
                  ? reason.message
                  : "Please reload and try again",
                true,
              ),
            );
            accept.disabled = false;
          });
        });
        actions.append(accept);
      }
      page.append(actions);
    }
    if (session.allowed_actions.make_counterproposal)
      page.append(renderDraft());
    if (session.customer_notification_status === "attention")
      page.append(
        notice(
          "Your return email needs attention. Keep this window open or restart from the merchant offer.",
          true,
        ),
      );

    const history = el("details", "lh-history");
    const historySummary = el("summary");
    historySummary.textContent = `Proposal ledger · ${session.proposal_ledger.length} version${session.proposal_ledger.length === 1 ? "" : "s"}`;
    const list = el("ol");
    for (const proposal of [...session.proposal_ledger].reverse()) {
      const row = el("li");
      const name = el("span");
      name.textContent = `v${proposal.proposal_version} · ${titleCase(proposal.proposer)}`;
      const value = el("span");
      value.textContent = money(proposal.total, proposal.currency);
      row.append(name, value);
      list.append(row);
    }
    history.append(historySummary, list);
    page.append(history);
    replace(page);
  };

  const connect = () => {
    if (
      opts.config.realtime === false ||
      !entry ||
      !open ||
      !session ||
      !["active", "agreed"].includes(session.lifecycle)
    )
      return;
    socket?.close();
    const url = new URL(
      `${opts.endpoint}/v1/haggles/${encodeURIComponent(entry.session_id)}/connect`,
    );
    url.protocol = url.protocol === "https:" ? "wss:" : "ws:";
    socket = new WebSocket(url, [
      "lets-haggle",
      `lh-token.${entry.participant_token}`,
    ]);
    socket.addEventListener("message", (event) => {
      try {
        const message = JSON.parse(String(event.data)) as {
          type?: string;
          data?: CustomerSession;
        };
        if (message.type === "snapshot" && message.data) {
          session = message.data;
          resetDraft();
          renderSession();
        }
      } catch {
        return;
      }
    });
    socket.addEventListener("close", () => {
      if (reconnectTimer !== null) window.clearTimeout(reconnectTimer);
      reconnectTimer = window.setTimeout(connect, 900);
    });
  };

  const loadSession = async (retry = false) => {
    if (!entry) return;
    for (let attempt = 0; attempt < (retry ? 24 : 1); attempt += 1) {
      const response = await fetch(
        `${opts.endpoint}/v1/haggles/${encodeURIComponent(entry.session_id)}/query`,
        {
          method: "POST",
          headers: { Authorization: `Bearer ${entry.participant_token}` },
        },
      );
      if (response.ok) {
        session = (await response.json()) as CustomerSession;
        merchant.textContent = session.merchant_display_name;
        resetDraft();
        renderSession();
        connect();
        return;
      }
      if (response.status !== 404 || !retry) break;
      await new Promise((resolve) => window.setTimeout(resolve, 250));
    }
    replace(
      notice(
        "The negotiation is taking a little longer to open. You can close this window and use the return email shortly.",
        true,
      ),
    );
  };

  const setOpen = (value: boolean) => {
    open = value;
    panel.dataset.open = String(value);
    backdrop.dataset.open = String(value);
    if (value) {
      if (session) renderSession();
      else if (entry) {
        replace(
          notice("Restoring your negotiation from the secure return link."),
        );
        void loadSession(true);
      } else renderEntry();
      window.setTimeout(() => close.focus(), 0);
    } else {
      socket?.close();
      socket = null;
      opts.root.dispatchEvent(
        new CustomEvent("lh:close", { bubbles: true, composed: true }),
      );
    }
  };

  close.addEventListener("click", () => setOpen(false));
  backdrop.addEventListener("click", () => setOpen(false));
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") setOpen(false);
  });

  return {
    show: () => setOpen(true),
    hide: () => setOpen(false),
  };
}
