import type {
  CustomerCommand,
  CustomerSession,
  DraftItem,
  Proposal,
} from "../contracts";
import { draftDiffers } from "../draft";
import { createDraftView } from "./draft-view";
import { button, el, money, notice, titleCase } from "./ui";

interface SessionViewOptions {
  session: CustomerSession;
  draft: DraftItem[];
  runCommand(command: CustomerCommand): Promise<void>;
}

function proposalTray(label: string, proposal?: Proposal): HTMLElement {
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
    value.textContent = `${item.quantity} × ${money(
      item.unit_amount,
      proposal.currency,
    )}`;
    row.append(itemName, value);
    node.append(row);
  }
  return node;
}

function agreementHandoff(session: CustomerSession): HTMLElement | null {
  if (session.lifecycle !== "agreed" || !session.agreement) return null;
  const handoff = el("section", "lh-handoff");
  const copy = el("div");
  const label = el("p", "lh-handoff-label");
  label.textContent = "Sealed agreement";
  const heading = el("h2");
  const description = el("p");
  const reference = el("code");
  reference.textContent = `Agreement ${session.agreement.agreement_id.slice(-12)} · terms ${session.agreement.terms_hash.slice(0, 8)}`;
  const checkout = session.checkout;
  if (!checkout || checkout.status === "preparing") {
    heading.textContent = "Preparing secure Checkout";
    description.textContent =
      "The exact accepted package is being prepared on the merchant's Stripe account.";
    const waiting = button("Preparing Checkout", "primary");
    waiting.disabled = true;
    copy.append(label, heading, description, reference);
    handoff.append(copy, waiting);
  } else if (
    checkout.mode === "stripe_hosted" &&
    checkout.status === "ready" &&
    checkout.checkout_url
  ) {
    heading.textContent = "Continue to merchant Checkout";
    description.textContent =
      "Stripe opens in a new page. The merchant manages payment, receipts, and fulfilment.";
    const link = el("a", "lh-button");
    link.dataset.kind = "primary";
    link.href = checkout.checkout_url;
    link.target = "_blank";
    link.rel = "noopener noreferrer";
    link.textContent = `Open Checkout · ${money(
      session.agreement.proposal.total,
      session.agreement.proposal.currency,
    )}`;
    copy.append(label, heading, description, reference);
    handoff.append(copy, link);
  } else if (checkout.mode === "merchant_managed") {
    heading.textContent = "The merchant will continue from here";
    description.textContent =
      "The sealed agreement is available to the merchant's payment system. Lets Haggle does not track payment.";
    copy.append(label, heading, description, reference);
    handoff.append(copy);
  } else {
    heading.textContent = "Checkout needs merchant attention";
    description.textContent =
      "Your agreement remains sealed. The merchant can repair Checkout or use the agreement in another payment flow.";
    copy.append(label, heading, description, reference);
    handoff.append(copy);
  }
  return handoff;
}

function proposalHistory(session: CustomerSession): HTMLElement {
  const history = el("details", "lh-history");
  const summary = el("summary");
  summary.textContent = `Proposal ledger · ${session.proposal_ledger.length} version${session.proposal_ledger.length === 1 ? "" : "s"}`;
  const list = el("ol");
  for (const proposal of [...session.proposal_ledger].reverse()) {
    const row = el("li");
    const name = el("span");
    name.textContent = `v${proposal.proposal_version} · ${titleCase(
      proposal.proposer,
    )}`;
    const value = el("span");
    value.textContent = money(proposal.total, proposal.currency);
    row.append(name, value);
    list.append(row);
  }
  history.append(summary, list);
  return history;
}

export function createSessionView(opts: SessionViewOptions): HTMLElement {
  const { session } = opts;
  const merchantName = session.merchant_display_name;
  const page = el("div");
  let acceptAction: HTMLButtonElement | null = null;
  let draftChanged = draftDiffers(opts.draft, session.current_proposal.items);
  const syncAcceptTone = (changed: boolean) => {
    draftChanged = changed;
    if (!acceptAction) return;
    if (changed) delete acceptAction.dataset.kind;
    else acceptAction.dataset.kind = "primary";
  };
  const headingRow = el("div", "lh-session-head");
  const headingCopy = el("div");
  const kicker = el("p", "lh-kicker");
  kicker.textContent = merchantName;
  const heading = el("h1", "lh-heading");
  heading.textContent = session.offer_name;
  const hasCustomerProposal = session.proposal_ledger.some(
    (proposal) => proposal.proposer === "customer",
  );
  const lede = el("p", "lh-lede");
  lede.textContent =
    session.lifecycle === "active"
      ? session.turn === "customer"
        ? hasCustomerProposal
          ? `${merchantName} replied. Accept this version or make another complete counteroffer.`
          : "Build a counteroffer or accept the listed package."
        : `Proposal sent. ${merchantName} usually replies within ${session.response_expectation_hours} hours.`
      : session.lifecycle === "agreed"
        ? "Both sides accepted this exact version."
        : `This negotiation is ${session.lifecycle}.`;
  headingCopy.append(kicker, heading, lede);
  const badge = el("span", "lh-badge");
  badge.dataset.tone = session.lifecycle === "agreed" ? "green" : "brass";
  badge.textContent =
    session.lifecycle === "active"
      ? session.turn === "customer"
        ? "Your turn"
        : `${merchantName}'s turn`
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
    proposalTray(merchantName, ownerProposal),
    center,
    proposalTray("You", customerProposal),
  );
  page.append(spine);

  const handoff = agreementHandoff(session);
  if (handoff) page.append(handoff);

  const renderDraft = () =>
    createDraftView({
      session,
      draft: opts.draft,
      runCommand: opts.runCommand,
      onChanged: syncAcceptTone,
    });

  if (session.allowed_actions.make_counterproposal && !hasCustomerProposal) {
    page.append(renderDraft());
  }

  if (
    session.allowed_actions.accept_proposal ||
    session.allowed_actions.decline
  ) {
    const actions = el("div", "lh-actions");
    if (session.allowed_actions.accept_proposal) {
      const accept = button(
        `${hasCustomerProposal ? `Accept ${merchantName}'s` : "Accept listed"} ${money(
          session.current_proposal.total,
          session.current_proposal.currency,
        )}`,
        draftChanged ? undefined : "primary",
      );
      acceptAction = accept;
      accept.addEventListener("click", () => {
        accept.disabled = true;
        void opts
          .runCommand({
            type: "AcceptProposal",
            payload: {
              organisation_id: "",
              session_id: session.session_id,
              command_id: crypto.randomUUID(),
              expected_session_version: session.session_version,
              proposal_version: session.current_proposal.proposal_version,
              terms_hash: session.current_proposal.terms_hash,
            },
          })
          .catch((reason: unknown) => {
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
    if (session.allowed_actions.decline) {
      const decline = button("Decline", "danger");
      decline.addEventListener("click", () => {
        decline.disabled = true;
        void opts
          .runCommand({
            type: "DeclineHaggleSession",
            payload: {
              organisation_id: "",
              session_id: session.session_id,
              command_id: crypto.randomUUID(),
              expected_session_version: session.session_version,
            },
          })
          .catch((reason: unknown) => {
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
    page.append(actions);
  }

  if (session.allowed_actions.make_counterproposal && hasCustomerProposal) {
    const counter = el("details", "lh-history");
    const summary = el("summary");
    summary.textContent = "Make another counteroffer";
    counter.append(summary, renderDraft());
    page.append(counter);
  }
  if (session.customer_notification_status === "attention")
    page.append(
      notice(
        "Your return email needs attention. Keep this window open or restart from the merchant offer.",
        true,
      ),
    );
  page.append(proposalHistory(session));
  return page;
}
