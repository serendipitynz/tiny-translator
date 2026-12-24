import { afterEach, describe, expect, it } from "vitest";
import { appearanceNotice } from "../appearance";
import { setDisplayLanguage } from "../display-language.svelte";
import { earlierCountLabel, earlierUnits } from "../earlier";
import { formatOptions } from "../formats";
import { directionLabel, emptyListWords } from "../history";
import { settingsIndicator } from "../indicator";
import { AUTO, detectionLabel } from "../languages";
import { displayLanguageOptions, idleReleaseOptions } from "../settings";
import { en } from "./en";
import { ja } from "./ja";

const JAPANESE = /[\u3000-\u30ff\u3400-\u9fff\uff00-\uffef]/;

/** Every wording under `value`, a function's for each of the values `args` offers it. */
function wordings(value: unknown, args: readonly unknown[][]): string[] {
  if (typeof value === "string") {
    return [value];
  }
  if (typeof value === "function") {
    const given = args.flatMap((some) => {
      try {
        return [String(value(...some))];
      } catch {
        // Arguments of the wrong kind for this wording; the ones it takes are among the others.
        return [];
      }
    });
    if (given.length === 0) {
      throw new Error(`no arguments fit ${value}`);
    }
    return given;
  }
  return Object.values(value as object).flatMap((inner) => wordings(inner, args));
}

/** The paths of the wordings, to compare what the two languages have. */
function paths(value: unknown, at = ""): string[] {
  return typeof value === "object" && value !== null
    ? Object.entries(value).flatMap(([key, inner]) => paths(inner, `${at}/${key}`))
    : [at];
}

const ARGS = [["x", "y", "z"], [null, null], [1, 1], [2, 3], [null, true], [1, false], [["x"], "y", "z"], [["x", "y"], "y", "z"]];

afterEach(() => setDisplayLanguage("ja"));

describe("the words", () => {
  it("are the same set in both languages", () => {
    // `Words` says so to the type check too, except where a Record or an array hides the keys.
    expect(paths(en).sort()).toEqual(paths(ja).sort());
  });

  it("hold no Japanese in English, and are never blank", () => {
    const words = wordings(en, ARGS);
    expect(words.length).toBeGreaterThan(paths(en).length);
    expect(words.filter((text) => JAPANESE.test(text) || text.trim() === "" || text.includes("undefined"))).toEqual([]);
  });

  it("are told in English once that is the display language", () => {
    setDisplayLanguage("en");
    expect(detectionLabel("ja")).toBe("Detected: Japanese");
    expect(detectionLabel(null)).toBe("Detected: unknown");
    expect(formatOptions("text")[0]).toEqual({ value: AUTO, label: "Auto (Plain text)" });
    expect(directionLabel({ sourceLang: null, targetLang: "en" })).toBe("Undetermined → English");
    expect(emptyListWords("a b")).toBe("No translation contains “a” and “b”.");
    expect(earlierCountLabel(earlierUnits([{ unit: 0, original: "a", translation: "b" }]))).toBe(
      "Earlier translations: 1",
    );
    expect(settingsIndicator(true, { phase: "available", version: "0.5.0" })?.words).toBe(
      "There is no model to translate with. You can get one in Settings. Version 0.5.0 is available. You can update in Settings",
    );
    expect(idleReleaseOptions(10).map((option) => option.label).slice(0, 4)).toEqual([
      "1 minute",
      "3 minutes",
      "5 minutes",
      "10 minutes (default)",
    ]);
    expect(
      appearanceNotice({
        appearance: { family: "standard", mode: "auto" },
        state: "unrecorded",
        stored: { family: "nord", mode: "dark" },
      })?.words,
    ).toContain("“nord”");
  });

  it("count one and many apart in English", () => {
    expect(en.history.count(1)).toBe("1 translation");
    expect(en.history.countOf(2, 12)).toBe("2 of 12 translations");
    expect(en.history.confirm(1, false)).toContain("the 1 saved translation.");
    expect(en.history.confirm(12, true)).toContain("all 12 saved translations, not only the ones your search found.");
  });

  it("name each display language in itself, whichever is shown", () => {
    const own = () => displayLanguageOptions().slice(1);
    const inJapanese = own();
    setDisplayLanguage("en");
    expect(own()).toEqual(inJapanese);
    expect(own().map((option) => option.label)).toEqual(["日本語", "English"]);
  });
});

describe("the screens and their helpers", () => {
  const sources = import.meta.glob<string>(["/src/**/*.svelte", "/src/**/*.ts", "!/src/**/*.test.ts", "!/src/lib/words/*"], {
    query: "?raw",
    import: "default",
    eager: true,
  });

  it("carry no Japanese of their own, which the display language could not change", () => {
    const found = Object.entries(sources).flatMap(([path, text]) =>
      text
        // Comments name the design's terms in Japanese; `[^:]` keeps the // of a URL.
        .replace(/<!--[\s\S]*?-->|\/\*[\s\S]*?\*\//g, "")
        .replace(/(^|[^:])\/\/.*$/gm, "$1")
        .split("\n")
        .filter((line) => JAPANESE.test(line))
        .map((line) => `${path}: ${line.trim()}`),
    );
    expect(Object.keys(sources).length).toBeGreaterThan(20);
    // The names each language has for itself: the display language's choices and the licence's.
    expect(found.sort()).toEqual([
      '/src/lib/models.ts: { value: "ja", label: "日本語" },',
      '/src/lib/settings.ts: { value: "ja", label: "日本語" },',
    ]);
  });
});
