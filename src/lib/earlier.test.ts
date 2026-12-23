import { describe, expect, it } from "vitest";
import { againLabel, earlierCountLabel, earlierUnits, translatedAgain } from "./earlier";

const units = earlierUnits([
  { unit: 0, original: "Open", translation: "開く" },
  { unit: 3, original: "Close", translation: "近い" },
]);

describe("translatedAgain", () => {
  it("changes the one part, told by its number rather than by its place in the list", () => {
    const after = translatedAgain(units, 3, "閉じる");
    expect(after[0]).toEqual(units[0]);
    expect(after[1]).toEqual({ unit: 3, original: "Close", translation: "閉じる", again: "changed" });
  });

  it("tells a translation that came out the same", () => {
    expect(translatedAgain(units, 0, "開く")[0].again).toBe("same");
  });
});

describe("earlierCountLabel", () => {
  it("counts the parts, and those translated again once there are any", () => {
    expect(earlierCountLabel(units)).toBe("以前の訳文: 2 件");
    expect(earlierCountLabel(translatedAgain(units, 3, "閉じる"))).toBe(
      "以前の訳文: 2 件 (訳し直し済み 1 件)",
    );
  });
});

describe("againLabel", () => {
  it("says nothing of a part that was left as it was", () => {
    expect(againLabel(null)).toBeNull();
    expect(againLabel("same")).toContain("同じ訳文");
  });
});
