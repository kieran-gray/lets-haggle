import type { PublicOffer, PublicOfferItem } from "../contracts";
import type { ResumeEntry } from "../config";
import { createTurnstileGate } from "../turnstile";
import { button, el, itemList, money, notice } from "./ui";

interface EntryViewOptions {
  offer: PublicOffer;
  grant: string;
  endpoint: string;
  sitekey?: string;
  localDemo: boolean;
  onOpening(): void;
  onCreated(entry: ResumeEntry): Promise<void>;
}

function scopeGroup(
  label: string,
  countLabel: string,
  items: PublicOfferItem[],
  currency: string,
  kind: "included" | "addon",
): HTMLElement {
  const group = el("section", "lh-scope-group");
  group.dataset.kind = kind;
  const heading = el("div", "lh-scope-heading");
  const name = el("strong");
  name.textContent = label;
  const count = el("span");
  count.textContent = countLabel;
  heading.append(name, count);
  group.append(heading, itemList(items, currency));
  return group;
}

export function createEntryView(opts: EntryViewOptions): HTMLElement {
  const page = el("div");
  const kicker = el("p", "lh-kicker");
  kicker.textContent = opts.offer.merchant_display_name;
  const heading = el("h1", "lh-heading");
  heading.textContent = opts.offer.name;
  heading.tabIndex = -1;
  heading.dataset.autofocus = "true";
  const lede = el("p", "lh-lede");
  lede.textContent =
    "Keep the listed package as shown, or start a private haggle to propose changes to its flexible terms.";
  page.append(kicker, heading, lede);

  const includedItems = opts.offer.items.filter((item) => item.quantity > 0);
  const addOnItems = opts.offer.items.filter((item) => item.quantity === 0);
  const entryGrid = el("div", "lh-entry");
  const packageCard = el("section", "lh-package");
  const summary = el("div", "lh-summary");
  const totalCopy = el("div");
  const totalLabel = el("span");
  totalLabel.textContent = "Listed package";
  const total = el("strong", "lh-total");
  total.textContent = money(opts.offer.baseline_total, opts.offer.currency);
  totalCopy.append(totalLabel, total);
  const summaryNote = el("div", "lh-summary-note");
  const includedCount = el("strong");
  includedCount.textContent = `${includedItems.length} included`;
  const addOnCount = el("span");
  addOnCount.textContent =
    addOnItems.length === 1
      ? "1 optional add-on"
      : `${addOnItems.length} optional add-ons`;
  summaryNote.append(includedCount, addOnCount);
  summary.append(totalCopy, summaryNote);
  const meta = el("div", "lh-entry-meta");
  const response = el("span");
  response.textContent = `Reply usually within ${opts.offer.response_expectation_hours} hours`;
  const termsLink = el("a");
  termsLink.href = opts.offer.terms_url;
  termsLink.target = "_blank";
  termsLink.rel = "noopener noreferrer";
  termsLink.textContent = "View terms";
  packageCard.append(
    summary,
    scopeGroup(
      "Included in the listed price",
      `${includedItems.length} ${includedItems.length === 1 ? "item" : "items"}`,
      includedItems,
      opts.offer.currency,
      "included",
    ),
  );
  if (addOnItems.length > 0)
    packageCard.append(
      scopeGroup(
        "Available to add",
        `${addOnItems.length} ${addOnItems.length === 1 ? "add-on" : "add-ons"}`,
        addOnItems,
        opts.offer.currency,
        "addon",
      ),
    );
  meta.append(response, termsLink);
  packageCard.append(meta);

  const form = el("form", "lh-start");
  const formCopyGroup = el("div", "lh-start-copy");
  const formHeading = el("h2");
  formHeading.textContent = "Start a private haggle";
  const formCopy = el("p");
  formCopy.textContent =
    "We will email one secure return link so you can come back. No marketing.";
  formCopyGroup.append(formHeading, formCopy);
  const formFields = el("div", "lh-start-fields");
  const label = el("label", "lh-label");
  label.htmlFor = "lh-email";
  label.textContent = "Email for your return link";
  const emailRow = el("div", "lh-email-row");
  const email = el("input", "lh-input");
  email.id = "lh-email";
  email.type = "email";
  email.autocomplete = "email";
  email.required = true;
  email.placeholder = "you@company.com";
  if (opts.localDemo) email.value = "judge@northline.demo";
  const verificationRow = el("div", "lh-verification-row");
  const verification = el("div", "lh-verification");
  if (opts.localDemo) verification.textContent = "Local verification ready";
  const turnstileNotice = el("a");
  turnstileNotice.href = "https://www.cloudflare.com/turnstile-privacy-policy/";
  turnstileNotice.target = "_blank";
  turnstileNotice.rel = "noopener noreferrer";
  turnstileNotice.textContent = "Protected by Turnstile";
  verificationRow.append(verification, turnstileNotice);
  const submit = button("Start private haggle", "primary");
  submit.type = "submit";
  submit.classList.add("lh-submit");
  emailRow.append(email, submit);
  formFields.append(label, emailRow, verificationRow);
  form.append(formCopyGroup, formFields);
  const gate = opts.sitekey
    ? createTurnstileGate(verification, opts.sitekey, "haggle-session")
    : null;
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (!gate || submit.disabled) return;
    submit.disabled = true;
    submit.textContent = "Starting…";
    const controller = new AbortController();
    void gate
      .token(controller.signal)
      .then(async (token) => {
        const response = await fetch(`${opts.endpoint}/v1/haggles`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            grant: opts.grant,
            email: email.value,
            token,
          }),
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
        opts.onOpening();
        await opts.onCreated(result);
      })
      .catch((reason: unknown) => {
        gate.reset();
        const message =
          reason instanceof Error ? reason.message : "Please try again";
        form.append(notice(message, true));
        submit.disabled = false;
        submit.textContent = "Start private haggle";
      });
  });
  entryGrid.append(packageCard, form);
  page.append(entryGrid);
  return page;
}
