import { describe, expect, it } from "vitest";
import { settingsIndicator } from "./indicator";

describe("settingsIndicator", () => {
  it("marks nothing while a model is present and no update is under way", () => {
    expect(settingsIndicator(false, { phase: "none" })).toBeNull();
  });

  it("alerts to a missing model and says where to fetch one", () => {
    const indicator = settingsIndicator(true, { phase: "none" });
    expect(indicator?.level).toBe("alert");
    expect(indicator?.words).toContain("モデルがありません");
    expect(indicator?.words).toContain("設定");
  });

  it("tells of a newer version as information, naming it", () => {
    const indicator = settingsIndicator(false, { phase: "available", version: "0.2.0" });
    expect(indicator?.level).toBe("info");
    expect(indicator?.words).toContain("0.2.0");
  });

  it("keeps the mark while the update downloads and installs", () => {
    expect(settingsIndicator(false, { phase: "downloading", version: "0.2.0", received: 1, total: 2 })?.level).toBe(
      "info",
    );
    expect(settingsIndicator(false, { phase: "installing", version: "0.2.0" })?.level).toBe("info");
  });

  it("alerts to an update that failed", () => {
    const indicator = settingsIndicator(false, { phase: "failed", version: "0.2.0", reason: "offline" });
    expect(indicator?.level).toBe("alert");
    expect(indicator?.words).toContain("更新できませんでした");
  });

  it("lets an alert outrank information and says both, the alert first", () => {
    const indicator = settingsIndicator(true, { phase: "available", version: "0.2.0" });
    expect(indicator?.level).toBe("alert");
    expect(indicator?.words.indexOf("モデル")).toBeLessThan(indicator?.words.indexOf("0.2.0") ?? -1);
  });
});
