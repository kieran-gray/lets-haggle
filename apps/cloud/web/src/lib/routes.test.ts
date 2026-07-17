import { describe, expect, it } from "vitest";
import { PRODUCT_SECTIONS, routes } from "./routes";

describe("product routes", () => {
  it("keeps negotiations and offers on direct product routes", () => {
    expect(routes.haggle("hgl_123")).toBe("/haggles/hgl_123");
    expect(routes.offer("ofr_123")).toBe("/offers/ofr_123");
  });

  it("exposes only implemented product sections", () => {
    expect(PRODUCT_SECTIONS).toEqual(["/", "/haggles", "/offers", "/settings"]);
    expect(routes.stripeSettings).toBe("/settings/stripe");
  });
});
