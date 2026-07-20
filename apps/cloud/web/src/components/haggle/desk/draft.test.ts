import { describe, expect, it } from "vitest";
import type { HaggleProposalItem } from "@/lib/api";
import {
  constrainUnitAmount,
  draftDiffersFromProposal,
  type HaggleDraft,
} from "./draft";

const currentItems: HaggleProposalItem[] = [
  {
    item_id: "retainer",
    name: "Creative studio retainer",
    quantity: 1,
    unit_amount: 600_000,
    required: true,
  },
];

const unchanged: HaggleDraft = [
  {
    item_id: "retainer",
    name: "Creative studio retainer",
    included: true,
    quantity: 1,
    unit_amount: 600_000,
    starting_unit_amount: 600_000,
    minimum_quantity: 1,
    maximum_quantity: 1,
    minimum_unit_amount: 480_000,
    maximum_unit_amount: 600_000,
    unit_amount_increment: 1_000,
    required: true,
  },
  {
    item_id: "priority",
    name: "Priority turnaround",
    included: false,
    quantity: 1,
    unit_amount: 200_000,
    starting_unit_amount: 200_000,
    minimum_quantity: 1,
    maximum_quantity: 1,
    minimum_unit_amount: 160_000,
    maximum_unit_amount: 200_000,
    unit_amount_increment: 1_000,
    required: false,
  },
];

describe("owner counteroffer draft", () => {
  it("does not treat an untouched complete proposal as a counteroffer", () => {
    expect(draftDiffersFromProposal(unchanged, { items: currentItems })).toBe(
      false,
    );
  });

  it("detects price, quantity, and feature changes", () => {
    expect(
      draftDiffersFromProposal(
        unchanged.map((item) =>
          item.item_id === "retainer"
            ? { ...item, unit_amount: 620_000 }
            : item,
        ),
        { items: currentItems },
      ),
    ).toBe(true);
    expect(
      draftDiffersFromProposal(
        unchanged.map((item) =>
          item.item_id === "retainer" ? { ...item, quantity: 2 } : item,
        ),
        { items: currentItems },
      ),
    ).toBe(true);
    expect(
      draftDiffersFromProposal(
        unchanged.map((item) =>
          item.item_id === "priority" ? { ...item, included: true } : item,
        ),
        { items: currentItems },
      ),
    ).toBe(true);
  });

  it("snaps amounts to the policy increment and clamps private bounds", () => {
    expect(constrainUnitAmount(193_020, 160_000, 200_000, 1_000)).toBe(193_000);
    expect(constrainUnitAmount(159_500, 160_000, 200_000, 1_000)).toBe(160_000);
    expect(constrainUnitAmount(205_000, 160_000, 199_500, 1_000)).toBe(199_000);
  });
});
