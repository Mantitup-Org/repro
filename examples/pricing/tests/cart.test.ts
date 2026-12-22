import { describe, expect, it } from "vitest";
import { totals } from "../src/cart";

describe("cart totals", () => {
  it("adds tax to taxable products only", () => {
    const result = totals([
      { sku: "mug", quantity: 1 },
      { sku: "tea", quantity: 2 },
    ]);
    expect(result.tax).toBe(100);
    expect(result.total).toBe(2700);
  });

  it("applies a discount code", () => {
    const result = totals([{ sku: "book", quantity: 1 }], "TEN");
    expect(result.discount).toBe(240);
  });

  it("ignores unknown codes", () => {
    const result = totals([{ sku: "tea", quantity: 1 }], "NOPE");
    expect(result.discount).toBe(0);
  });
});
