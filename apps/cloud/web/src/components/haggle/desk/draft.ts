import type { HaggleProposal, OwnerHaggle } from "@/lib/api";

export type HaggleDraft = Array<{
  item_id: string;
  name: string;
  included: boolean;
  quantity: number;
  unit_amount: number;
  starting_unit_amount: number;
  minimum_quantity: number;
  maximum_quantity: number;
  minimum_unit_amount: number;
  maximum_unit_amount: number;
  unit_amount_increment: number;
  required: boolean;
}>;

export function draftFor(session: OwnerHaggle): HaggleDraft {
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
    const constraint = constraints.get(item.item_id);
    const unitAmount =
      current.get(item.item_id)?.unit_amount ?? item.unit_amount;
    return {
      item_id: item.item_id,
      name: item.name,
      included: current.has(item.item_id),
      quantity: current.get(item.item_id)?.quantity ?? item.quantity,
      unit_amount: unitAmount,
      starting_unit_amount: unitAmount,
      minimum_quantity: Math.max(1, constraint?.minimum_quantity ?? 1),
      maximum_quantity: constraint?.maximum_quantity ?? 10_000,
      minimum_unit_amount: constraint?.minimum_unit_amount ?? 0,
      maximum_unit_amount: constraint?.maximum_unit_amount ?? 100_000_000,
      unit_amount_increment: constraint?.unit_amount_increment ?? 1,
      required: item.required,
    };
  });
}

export function constrainUnitAmount(
  value: number,
  minimum: number,
  maximum: number,
  increment: number,
): number {
  const safeMinimum = Number.isSafeInteger(minimum) ? Math.max(0, minimum) : 0;
  const safeMaximum =
    Number.isSafeInteger(maximum) && maximum >= safeMinimum
      ? maximum
      : safeMinimum;
  const safeIncrement =
    Number.isSafeInteger(increment) && increment > 0 ? increment : 1;
  const target = Number.isFinite(value) ? Math.round(value) : safeMinimum;
  const lastStep =
    safeMinimum +
    Math.floor((safeMaximum - safeMinimum) / safeIncrement) * safeIncrement;
  const constrained =
    safeMinimum +
    Math.round((target - safeMinimum) / safeIncrement) * safeIncrement;
  return Math.min(lastStep, Math.max(safeMinimum, constrained));
}

export function draftDiffersFromProposal(
  draft: HaggleDraft,
  proposal: Pick<HaggleProposal, "items">,
): boolean {
  const current = new Map(proposal.items.map((item) => [item.item_id, item]));
  if (draft.filter((item) => item.included).length !== proposal.items.length)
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
