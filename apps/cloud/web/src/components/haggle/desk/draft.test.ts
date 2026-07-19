import { describe, expect, it } from "vitest";
import type { HaggleProposalItem } from "@/lib/api";
import { draftDiffersFromProposal, type HaggleDraft } from "./draft";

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
    required: true,
  },
  {
    item_id: "priority",
    name: "Priority turnaround",
    included: false,
    quantity: 1,
    unit_amount: 200_000,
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
});
