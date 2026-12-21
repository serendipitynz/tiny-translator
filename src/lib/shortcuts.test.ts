import { describe, expect, it } from "vitest";
import {
  isCloseWindowShortcut,
  isCopyTranslationShortcut,
  isOpenSettingsShortcut,
  isTranslateShortcut,
} from "./shortcuts";

type Keys = Parameters<typeof isTranslateShortcut>[0];

const keys = (key: string, rest: Partial<Keys>): Keys => ({
  key,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  isComposing: false,
  keyCode: 0,
  ...rest,
});

describe("isTranslateShortcut", () => {
  const press = (rest: Partial<Keys>) => isTranslateShortcut(keys("Enter", { keyCode: 13, ...rest }));

  it("takes Ctrl+Enter and Cmd+Enter", () => {
    expect(press({ ctrlKey: true })).toBe(true);
    expect(press({ metaKey: true })).toBe(true);
  });

  it("leaves a plain Enter and other keys to the field", () => {
    expect(press({})).toBe(false);
    expect(isTranslateShortcut(keys("a", { ctrlKey: true }))).toBe(false);
  });

  it("leaves an Enter that commits IME composition alone", () => {
    expect(press({ metaKey: true, isComposing: true })).toBe(false);
    expect(press({ metaKey: true, keyCode: 229 })).toBe(false);
  });
});

describe("isCopyTranslationShortcut", () => {
  it("takes Ctrl+Shift+C and Cmd+Shift+C, whichever case the key arrives in", () => {
    expect(isCopyTranslationShortcut(keys("C", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(isCopyTranslationShortcut(keys("c", { metaKey: true, shiftKey: true }))).toBe(true);
  });

  it("leaves the plain copy and Shift+C to the field", () => {
    expect(isCopyTranslationShortcut(keys("c", { metaKey: true }))).toBe(false);
    expect(isCopyTranslationShortcut(keys("C", { shiftKey: true }))).toBe(false);
  });

  it("does nothing while an IME is composing", () => {
    expect(isCopyTranslationShortcut(keys("C", { metaKey: true, shiftKey: true, isComposing: true }))).toBe(false);
  });
});

describe("isCloseWindowShortcut", () => {
  const press = (
    key: string,
    { altKey = false, code = "KeyQ", ...rest }: Partial<Keys> & { altKey?: boolean; code?: string },
  ) => isCloseWindowShortcut({ ...keys(key, rest), altKey, code });

  it("takes Cmd+Q, whichever case the key arrives in", () => {
    expect(press("q", { metaKey: true })).toBe(true);
    expect(press("Q", { metaKey: true })).toBe(true);
  });

  it("takes Cmd+Q where Q sits elsewhere on a Latin layout, and not the letter on the Q key", () => {
    expect(press("q", { metaKey: true, code: "KeyA" })).toBe(true);
    expect(press("a", { metaKey: true, code: "KeyQ" })).toBe(false);
  });

  it("takes the Q key while an IME reports something other than a Latin letter", () => {
    expect(press("た", { metaKey: true })).toBe(true);
    expect(press("Process", { metaKey: true, keyCode: 229 })).toBe(true);
    expect(press("た", { metaKey: true, code: "KeyT" })).toBe(false);
  });

  it("leaves Cmd+Shift+Q, Option+Cmd+Q, Ctrl+Q and a plain Q alone", () => {
    expect(press("Q", { metaKey: true, shiftKey: true })).toBe(false);
    expect(press("q", { metaKey: true, altKey: true })).toBe(false);
    expect(press("q", { ctrlKey: true })).toBe(false);
    expect(press("q", {})).toBe(false);
  });
});

describe("isOpenSettingsShortcut", () => {
  const press = (
    key: string,
    { altKey = false, code = "Comma", ...rest }: Partial<Keys> & { altKey?: boolean; code?: string },
  ) => isOpenSettingsShortcut({ ...keys(key, rest), altKey, code });

  it("takes Ctrl+,", () => {
    expect(press(",", { ctrlKey: true })).toBe(true);
  });

  it("takes Ctrl+, where the comma sits elsewhere, and not another character on the comma key", () => {
    expect(press(",", { ctrlKey: true, code: "KeyM" })).toBe(true);
    expect(press(";", { ctrlKey: true })).toBe(false);
  });

  it("takes the comma key while an IME reports no character, but not while it is composing", () => {
    expect(press("Process", { ctrlKey: true, keyCode: 229 })).toBe(true);
    expect(press("、", { ctrlKey: true })).toBe(true);
    expect(press("Process", { ctrlKey: true, keyCode: 229, isComposing: true })).toBe(false);
  });

  it("leaves Cmd+, to the menu, and Ctrl+Shift+, Ctrl+Alt+, and a plain comma alone", () => {
    expect(press(",", { metaKey: true })).toBe(false);
    expect(press("<", { ctrlKey: true, shiftKey: true })).toBe(false);
    expect(press(",", { ctrlKey: true, altKey: true })).toBe(false);
    expect(press(",", {})).toBe(false);
  });
});
