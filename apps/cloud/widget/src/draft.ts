import type { CustomerSession, DraftItem, ProposalItem } from "./contracts";

export const MAX_UNIT_AMOUNT = 100_000_000;

export interface ComparableDraftItem {
  item_id: string;
  included: boolean;
  quantity: number;
  unit_amount: number;
}

export interface ComparableProposalItem {
  item_id: string;
  quantity: number;
  unit_amount: number;
}

export function draftDiffersFromProposal(
  draft: ComparableDraftItem[],
  proposal: ComparableProposalItem[],
): boolean {
  const current = new Map(proposal.map((item) => [item.item_id, item]));
  if (draft.filter((item) => item.included).length !== proposal.length)
    return true;
  return draft.some((item) => {
    const currentItem = current.get(item.item_id);
    if (!item.included) return currentItem !== undefined;
    return (
      !currentItem ||
      item.quantity !== currentItem.quantity ||
      item.unit_amount !== currentItem.unit_amount
    );
  });
}

export function createDraft(session: CustomerSession): DraftItem[] {
  const current = new Map(
    session.current_proposal.items.map((item) => [item.item_id, item]),
  );
  const constraints = new Map(
    session.editable_constraints.map((constraint) => [
      constraint.item_id,
      constraint,
    ]),
  );
  return session.offer_items.map((item) => {
    const unitAmount =
      current.get(item.item_id)?.unit_amount ?? item.unit_amount;
    return {
      offer: item,
      included: current.has(item.item_id),
      quantity: current.get(item.item_id)?.quantity ?? item.quantity,
      unitAmount,
      startingUnitAmount: unitAmount,
      unitAmountIncrement:
        constraints.get(item.item_id)?.unit_amount_increment ?? 1,
    };
  });
}

export function constrainUnitAmount(
  value: number,
  reference: number,
  increment: number,
): number {
  const safeReference =
    Number.isSafeInteger(reference) &&
    reference >= 0 &&
    reference <= MAX_UNIT_AMOUNT
      ? reference
      : 0;
  const safeIncrement =
    Number.isSafeInteger(increment) && increment > 0 ? increment : 1;
  const target = Number.isFinite(value) ? Math.round(value) : safeReference;
  const minimum =
    ((safeReference % safeIncrement) + safeIncrement) % safeIncrement;
  const maximum =
    safeReference +
    Math.floor((MAX_UNIT_AMOUNT - safeReference) / safeIncrement) *
      safeIncrement;
  const constrained =
    safeReference +
    Math.round((target - safeReference) / safeIncrement) * safeIncrement;
  return Math.min(maximum, Math.max(minimum, constrained));
}

export function draftTotal(draft: DraftItem[]): number {
  return draft.reduce(
    (total, item) =>
      total + (item.included ? item.quantity * item.unitAmount : 0),
    0,
  );
}

export function draftProposalItems(draft: DraftItem[]): ComparableDraftItem[] {
  return draft.map((item) => ({
    item_id: item.offer.item_id,
    included: item.included,
    quantity: item.quantity,
    unit_amount: item.unitAmount,
  }));
}

export function draftDiffers(
  draft: DraftItem[],
  proposal: ProposalItem[],
): boolean {
  return draftDiffersFromProposal(draftProposalItems(draft), proposal);
}
