import type { HaggleProposal, OwnerHaggle } from "@/lib/api";

export type HaggleDraft = Array<{
  item_id: string;
  name: string;
  included: boolean;
  quantity: number;
  unit_amount: number;
  required: boolean;
}>;

export function draftFor(session: OwnerHaggle): HaggleDraft {
  const current = new Map(
    session.current_proposal.items.map((item) => [item.item_id, item]),
  );
  return session.offer_items.map((item) => ({
    item_id: item.item_id,
    name: item.name,
    included: current.has(item.item_id),
    quantity: current.get(item.item_id)?.quantity ?? item.quantity,
    unit_amount: current.get(item.item_id)?.unit_amount ?? item.unit_amount,
    required: item.required,
  }));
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
