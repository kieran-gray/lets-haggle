import { describe, expect, it } from "vitest";
import type { StripeConnection } from "@/lib/api";
import {
  completedInitialStripeSetup,
  hasUsableStripeCatalog,
  preferredStripeEnvironment,
} from "./readiness";

function connection(patch: Partial<StripeConnection> = {}): StripeConnection {
  return {
    stripe_connection_id: "stc_1",
    organisation_id: "org_1",
    environment: "sandbox",
    state: "active",
    stripe_account_id: "acct_1",
    display_name: "Acme",
    last_error_code: null,
    created_at: "2026-07-17T10:00:00Z",
    updated_at: "2026-07-17T10:00:00Z",
    catalog: {
      state: "ready",
      product_count: 2,
      price_count: 3,
      eligible_price_count: 2,
      last_synced_at: "2026-07-17T10:01:00Z",
      last_error_code: null,
    },
    ...patch,
  };
}

describe("Stripe readiness", () => {
  it("requires a completed import before releasing first-run setup", () => {
    expect(completedInitialStripeSetup([])).toBe(false);
    expect(
      completedInitialStripeSetup([
        connection({
          catalog: {
            state: "ready",
            product_count: 0,
            price_count: 0,
            eligible_price_count: 0,
            last_synced_at: "2026-07-17T10:01:00Z",
            last_error_code: null,
          },
        }),
      ]),
    ).toBe(false);
  });

  it("does not lock a merchant out again after a successful import", () => {
    expect(
      completedInitialStripeSetup([
        connection({ state: "disconnected", stripe_account_id: null }),
      ]),
    ).toBe(true);
    expect(
      hasUsableStripeCatalog([
        connection({ state: "disconnected", stripe_account_id: null }),
      ]),
    ).toBe(false);
  });

  it("only treats an active current snapshot as usable", () => {
    expect(hasUsableStripeCatalog([connection()])).toBe(true);
    expect(
      hasUsableStripeCatalog([
        connection({
          catalog: {
            state: "attention",
            product_count: 2,
            price_count: 3,
            eligible_price_count: 2,
            last_synced_at: "2026-07-17T10:01:00Z",
            last_error_code: "stripe_unavailable",
          },
        }),
      ]),
    ).toBe(false);
  });

  it("resumes an existing environment before suggesting sandbox", () => {
    expect(preferredStripeEnvironment([])).toBe("sandbox");
    expect(
      preferredStripeEnvironment([
        connection({ environment: "live", state: "pending" }),
      ]),
    ).toBe("live");
  });
});
