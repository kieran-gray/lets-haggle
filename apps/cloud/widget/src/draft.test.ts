import { describe, expect, it } from "vitest";
import {
  constrainUnitAmount,
  draftDiffersFromProposal,
  MAX_UNIT_AMOUNT,
} from "./draft";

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

  it("keeps entered prices on the valid increment anchored to the proposal", () => {
    expect(constrainUnitAmount(9_349, 10_050, 100)).toBe(9_350);
    expect(constrainUnitAmount(-500, 10_050, 100)).toBe(50);
    expect(constrainUnitAmount(Number.NaN, 10_050, 100)).toBe(10_050);
    expect(constrainUnitAmount(MAX_UNIT_AMOUNT + 500, 10_050, 100)).toBe(
      99_999_950,
    );
  });
});
