import { afterEach, describe, expect, it } from "vitest";
import { setDisplayLanguage } from "./display-language.svelte";
import { startupDescriptions } from "./startup-descriptions";

afterEach(() => setDisplayLanguage("ja"));

const MACOS_WORDS = ["macOS", "Cmd", "Option", "Dock"];
const WINDOWS_WORDS = ["Windows", "Ctrl", "通知領域"];

describe("startupDescriptions", () => {
  describe("on macOS", () => {
    const words = startupDescriptions(true);

    it("tells of Cmd+C for 2 回コピー", () => {
      expect(words.doubleCopy).toContain("Cmd+C を素早く 2 回押す");
    });

    it("reopens from the Dock and quits with Option+Cmd+Q or the Dock menu", () => {
      expect(words.runInBackground).toContain("Dock のアイコンから開き直せます");
      expect(words.runInBackground).toContain("Option+Cmd+Q か Dock のメニューの「終了」");
    });

    it("names nothing of Windows", () => {
      for (const text of Object.values(words)) {
        for (const word of WINDOWS_WORDS) {
          expect(text).not.toContain(word);
        }
      }
    });
  });

  describe("on Windows", () => {
    const words = startupDescriptions(false);

    it("tells of Ctrl+C for 2 回コピー", () => {
      expect(words.doubleCopy).toContain("Ctrl+C を素早く 2 回押す");
    });

    it("reopens and quits from the notification area's icon", () => {
      expect(words.runInBackground).toContain("通知領域のアイコンから開き直せます");
      expect(words.runInBackground).toContain("通知領域のアイコンのメニューの「終了」");
    });

    it("names nothing of macOS", () => {
      for (const text of Object.values(words)) {
        for (const word of MACOS_WORDS) {
          expect(text).not.toContain(word);
        }
      }
    });
  });

  it("tells of one OS alone in English too", () => {
    setDisplayLanguage("en");
    const macos = Object.values(startupDescriptions(true)).join(" ");
    expect(macos).toContain("press Cmd+C twice");
    expect(macos).toContain("Option+Cmd+Q");
    expect(macos).not.toMatch(/Windows|Ctrl|notification area/);
    const windows = Object.values(startupDescriptions(false)).join(" ");
    expect(windows).toContain("press Ctrl+C twice");
    expect(windows).toContain("choose “Exit”");
    expect(windows).not.toMatch(/macOS|Cmd|Option|Dock/);
  });
});
