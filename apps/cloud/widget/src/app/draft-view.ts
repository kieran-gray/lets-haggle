import type { CustomerCommand, CustomerSession, DraftItem } from "../contracts";
import {
  constrainUnitAmount,
  draftDiffers,
  draftProposalItems,
  draftTotal,
  MAX_UNIT_AMOUNT,
} from "../draft";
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
  const commitDraftAmounts: Array<() => void> = [];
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
  for (const [index, item] of opts.draft.entries()) {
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
    const increment = Math.max(1, item.unitAmountIncrement);
    const minimum =
      ((item.startingUnitAmount % increment) + increment) % increment;
    const maximum =
      item.startingUnitAmount +
      Math.floor((MAX_UNIT_AMOUNT - item.startingUnitAmount) / increment) *
        increment;
    amount.min = (minimum / 100).toFixed(2);
    amount.max = (maximum / 100).toFixed(2);
    amount.step = (increment / 100).toFixed(2);
    amount.value = (item.unitAmount / 100).toFixed(2);
    amount.id = `lh-unit-amount-${index}`;
    amount.setAttribute("aria-label", `${item.offer.name} unit amount`);
    const amountReference = el("div", "lh-draft-reference");
    const referenceCopy = el("small");
    referenceCopy.textContent = `Started at ${money(
      item.startingUnitAmount,
      opts.session.current_proposal.currency,
    )}`;
    const resetAmount = el("button", "lh-reset");
    resetAmount.type = "button";
    resetAmount.textContent = "Reset";
    resetAmount.setAttribute(
      "aria-label",
      `Reset ${item.offer.name} unit price to ${money(
        item.startingUnitAmount,
        opts.session.current_proposal.currency,
      )}`,
    );
    amountReference.append(referenceCopy, resetAmount);
    const syncAmountReference = () => {
      resetAmount.hidden =
        amount.disabled || item.unitAmount === item.startingUnitAmount;
    };
    amount.addEventListener("input", () => {
      item.unitAmount = Math.min(
        MAX_UNIT_AMOUNT,
        Math.max(0, Math.round((Number(amount.value) || 0) * 100)),
      );
      syncAmountReference();
      syncTotal();
    });
    const commitAmount = () => {
      item.unitAmount = constrainUnitAmount(
        item.unitAmount,
        item.startingUnitAmount,
        increment,
      );
      amount.value = (item.unitAmount / 100).toFixed(2);
      syncAmountReference();
      syncTotal();
    };
    amount.addEventListener("change", commitAmount);
    commitDraftAmounts.push(commitAmount);
    resetAmount.addEventListener("click", () => {
      item.unitAmount = item.startingUnitAmount;
      amount.value = (item.unitAmount / 100).toFixed(2);
      syncAmountReference();
      syncTotal();
      amount.focus();
    });
    const amountControl = el("div", "lh-draft-control");
    const amountField = el("label");
    amountField.htmlFor = amount.id;
    const amountLabel = el("span");
    amountLabel.textContent = `Unit price · ${money(
      increment,
      opts.session.current_proposal.currency,
    )} steps`;
    amountField.append(amountLabel, amount);
    amountControl.append(amountField, amountReference);
    const syncAvailability = () => {
      quantity.disabled =
        !item.included || !item.offer.customer_can_change_quantity;
      amount.disabled =
        !item.included || !item.offer.customer_can_suggest_unit_amount;
      syncAmountReference();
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
    for (const commitAmount of commitDraftAmounts) commitAmount();
    if (!draftDiffers(opts.draft, opts.session.current_proposal.items)) return;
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
