import { describe, expect, it } from "vitest";
import { formatMoney, percentOf } from "../src/money";

describe("money", () => {
  it("formats cents as dollars", () => {
    expect(formatMoney(1250)).toBe("$12.50");
  });

  it("rounds percentages to the nearest cent", () => {
    expect(percentOf(1999, 10)).toBe(200);
  });
});
