import { describe, expect, it } from "vitest";
import { queryKeys } from "./keys";

const ORG = "org_1";

function isPrefixOf(prefix: readonly unknown[], key: readonly unknown[]) {
  return prefix.every((part, index) => key[index] === part);
}

describe("queryKeys hierarchy", () => {
  it("keeps offer reads below the organisation offer root", () => {
    const detail = queryKeys.offers.detail(ORG, "offer_1");
    expect(isPrefixOf(queryKeys.org(ORG), detail)).toBe(true);
    expect(isPrefixOf(queryKeys.offers.root(ORG), detail)).toBe(true);
  });

  it("keeps haggle reads below the organisation haggle root", () => {
    const detail = queryKeys.haggles.detail(ORG, "session_1");
    expect(isPrefixOf(queryKeys.org(ORG), detail)).toBe(true);
    expect(isPrefixOf(queryKeys.haggles.root(ORG), detail)).toBe(true);
  });

  it("isolates different organisations", () => {
    expect(queryKeys.offers.list("org_2")).not.toEqual(
      queryKeys.offers.list(ORG),
    );
  });
});
