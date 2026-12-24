import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { en } from "./words/en";
import { ja, type Words } from "./words/ja";

/** A 表示言語 (doc-1 §8.6): what the app's own words are in, whatever is being translated. */
export type DisplayLanguage = "ja" | "en";

const WORDS: Record<DisplayLanguage, Words> = { ja, en };

let current = $state<DisplayLanguage>("ja");

export function displayLanguage(): DisplayLanguage {
  return current;
}

export function setDisplayLanguage(language: DisplayLanguage): void {
  current = language;
}

/**
 * The app's words in the display language. Reactive, so markup and `$derived` that read it change with
 * the language; anything kept in state for later is kept as [`Told`] rather than as its words.
 */
export function t(): Words {
  return WORDS[current];
}

/** Something told on the screen until the next operation, as the words it has in the display language. */
export type Told = () => string;

/**
 * Takes the display language from Rust, which resolves the OS's (`src-tauri/src/display_language.rs`),
 * and follows it from then on. Awaited before the screen is mounted, so no other language is drawn first.
 */
export async function followDisplayLanguage(): Promise<void> {
  let heard = false;
  const draw = (language: DisplayLanguage) => {
    setDisplayLanguage(language);
    document.documentElement.lang = language;
  };
  try {
    await listen<DisplayLanguage>("display-language", ({ payload }) => {
      heard = true;
      draw(payload);
    });
    const language = await invoke<DisplayLanguage>("display_language");
    if (!heard) {
      draw(language);
    }
  } catch (error) {
    // The screen is worth more than its language: drawn in the WebView's own guess at the OS's.
    console.error(`could not read the display language: ${error}`);
    draw(navigator.language.startsWith("ja") ? "ja" : "en");
  }
}
