import { describe, expect, it } from "vitest";
import { clearBlocker, copyBlocker, swapBlocker, translateBlocker } from "./blockers";

describe("translateBlocker", () => {
  it("blocks an empty source and one of whitespace only", () => {
    expect(translateBlocker("")).not.toBeNull();
    expect(translateBlocker(" \n\t")).not.toBeNull();
  });

  it("lets a source with text through", () => {
    expect(translateBlocker(" Hello ")).toBeNull();
  });
});

describe("copyBlocker", () => {
  it("names the pane that has nothing to copy", () => {
    expect(copyBlocker("", "translation")).toContain("訳文");
    expect(copyBlocker("", "source")).toContain("原文");
  });

  it("lets whitespace be copied, since it is what the pane holds", () => {
    expect(copyBlocker(" ", "source")).toBeNull();
  });
});

describe("clearBlocker", () => {
  it("blocks only a source that is already empty", () => {
    expect(clearBlocker("")).not.toBeNull();
    expect(clearBlocker(" ")).toBeNull();
  });
});

describe("swapBlocker", () => {
  it("blocks the swap only while translating", () => {
    expect(swapBlocker(true)).not.toBeNull();
    expect(swapBlocker(false)).toBeNull();
  });
});
