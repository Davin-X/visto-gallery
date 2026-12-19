import { describe, expect, it } from "vitest";
import { isRuleComplete } from "./SmartRulesEditor";

describe("isRuleComplete", () => {
  it("needs a source path or an ordered, non-negative bound", () => {
    expect(isRuleComplete({ field: "source", negate: false })).toBe(false);
    expect(isRuleComplete({ field: "source", negate: true, path: "/a" })).toBe(true);
    expect(isRuleComplete({ field: "size", negate: false })).toBe(false);
    expect(isRuleComplete({ field: "duration", negate: false, min: 0 })).toBe(true);
    expect(isRuleComplete({ field: "size", negate: false, min: 5, max: 1 })).toBe(false);
  });
});
