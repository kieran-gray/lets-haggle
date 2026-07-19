import type { CustomerCommand, CustomerSession, DraftItem } from "../contracts";
import { draftDiffers, draftProposalItems, draftTotal } from "../draft";
import { button, el, money, notice } from "./ui";

interface DraftViewOptions {
  session: CustomerSession;
  draft: DraftItem[];
  runCommand(command: CustomerCommand): Promise<void>;
  onChanged?(changed: boolean): void;
}

export function createDraftView(opts: DraftViewOptions): HTMLElement {
  const section = el("section", "lh-draft");
  const heading = el("h2");
  heading.textContent = "Make your counteroffer";
  const copy = el("p");
  copy.textContent =
    "Your counter is one complete package you are ready to accept.";
  section.append(heading, copy);
  let totalValue: HTMLElement | null = null;
  let send: HTMLButtonElement | null = null;
  let counterActions: HTMLElement | null = null;
  const syncTotal = () => {
    const value = money(
      draftTotal(opts.draft),
      opts.session.current_proposal.currency,
    );
    const changed = draftDiffers(
      opts.draft,
      opts.session.current_proposal.items,
    );
    if (totalValue) totalValue.textContent = value;
    if (send) send.textContent = `Offer ${value}`;
    if (counterActions) counterActions.hidden = !changed;
    opts.onChanged?.(changed);
  };
  for (const item of opts.draft) {
    const row = el("div", "lh-draft-row");
    const included = el("input", "lh-check");
    included.type = "checkbox";
    included.checked = item.included;
    included.disabled = item.offer.required || !item.offer.customer_can_remove;
    included.setAttribute("aria-label", `Include ${item.offer.name}`);
    const name = el("div");
    const strong = el("strong");
    strong.textContent = item.offer.name;
    const detail = el("small");
    name.append(strong, detail);
    const quantity = el("input", "lh-number");
    quantity.type = "number";
    quantity.min = "1";
    quantity.step = "1";
    quantity.value = String(item.quantity);
    quantity.setAttribute("aria-label", `${item.offer.name} quantity`);
    quantity.addEventListener("input", () => {
      item.quantity = Math.max(1, Number(quantity.value) || 1);
      syncTotal();
    });
    const quantityControl = el("label", "lh-draft-control");
    const quantityLabel = el("span");
    quantityLabel.textContent = "Quantity";
    quantityControl.append(quantityLabel, quantity);
    const amount = el("input", "lh-number lh-amount");
    amount.type = "number";
    amount.min = "0";
    amount.step = "0.01";
    amount.value = (item.unitAmount / 100).toFixed(2);
    amount.setAttribute("aria-label", `${item.offer.name} unit amount`);
    amount.addEventListener("input", () => {
      item.unitAmount = Math.max(
        0,
        Math.round((Number(amount.value) || 0) * 100),
      );
      syncTotal();
    });
    const amountControl = el("label", "lh-draft-control");
    const amountLabel = el("span");
    amountLabel.textContent = "Unit price";
    amountControl.append(amountLabel, amount);
    const syncAvailability = () => {
      quantity.disabled =
        !item.included || !item.offer.customer_can_change_quantity;
      amount.disabled =
        !item.included || !item.offer.customer_can_suggest_unit_amount;
      if (item.offer.quantity === 0)
        detail.textContent = item.included
          ? "Optional add-on · Included in your offer"
          : "Optional add-on · Not included";
      else
        detail.textContent = item.included
          ? "Included in the starting price"
          : "Removed from your offer";
    };
    included.addEventListener("change", () => {
      item.included = included.checked;
      if (item.included) {
        item.quantity = Math.max(1, item.quantity);
        quantity.value = String(item.quantity);
      }
      syncAvailability();
      syncTotal();
    });
    syncAvailability();
    row.append(included, name, quantityControl, amountControl);
    section.append(row);
  }
  const totalRow = el("div", "lh-draft-total");
  const totalLabel = el("span");
  totalLabel.textContent = "Your complete offer";
  totalValue = el("strong");
  totalRow.append(totalLabel, totalValue);
  section.append(totalRow);
  counterActions = el("div", "lh-actions");
  send = button("", "primary");
  send.addEventListener("click", () => {
    if (!send) return;
    send.disabled = true;
    void opts
      .runCommand({
        type: "MakeCounterProposal",
        payload: {
          organisation_id: "",
          session_id: opts.session.session_id,
          command_id: crypto.randomUUID(),
          expected_session_version: opts.session.session_version,
          based_on_proposal_version:
            opts.session.current_proposal.proposal_version,
          proposal: {
            items: draftProposalItems(opts.draft),
            note: null,
          },
        },
      })
      .catch((reason: unknown) => {
        section.append(
          notice(
            reason instanceof Error
              ? reason.message
              : "Please reload and try again",
            true,
          ),
        );
        if (send) send.disabled = false;
      });
  });
  counterActions.append(send);
  section.append(counterActions);
  syncTotal();
  return section;
}
