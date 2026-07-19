import { describe, expect, it } from "vitest";
import { draftDiffersFromProposal } from "./draft";

const current = [
  {
    item_id: "retainer",
    quantity: 1,
    unit_amount: 600_000,
  },
];

const unchanged = [
  {
    item_id: "retainer",
    included: true,
    quantity: 1,
    unit_amount: 600_000,
  },
  {
    item_id: "priority",
    included: false,
    quantity: 0,
    unit_amount: 200_000,
  },
];

describe("customer counteroffer draft", () => {
  it("does not treat the current complete proposal as a counteroffer", () => {
    expect(draftDiffersFromProposal(unchanged, current)).toBe(false);
  });

  it("detects price, quantity, and add-on changes", () => {
    expect(
      draftDiffersFromProposal(
        unchanged.map((item) =>
          item.item_id === "retainer"
            ? { ...item, unit_amount: 620_000 }
            : item,
        ),
        current,
      ),
    ).toBe(true);
    expect(
      draftDiffersFromProposal(
        unchanged.map((item) =>
          item.item_id === "retainer" ? { ...item, quantity: 2 } : item,
        ),
        current,
      ),
    ).toBe(true);
    expect(
      draftDiffersFromProposal(
        unchanged.map((item) =>
          item.item_id === "priority"
            ? { ...item, included: true, quantity: 1 }
            : item,
        ),
        current,
      ),
    ).toBe(true);
  });
});
