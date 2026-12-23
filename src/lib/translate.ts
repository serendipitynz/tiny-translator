import { Channel, invoke } from "@tauri-apps/api/core";

/** How a translation ended: the engine finished it, or it was stopped first. */
export type Outcome = "done" | "stopped";

/** How the original is read (doc-1 §7.1): its structure is kept in the translation. */
export type Format = "text" | "markdown" | "json" | "arb" | "strings" | "html";

/**
 * The 翻訳しないキー until the settings are read (doc-1 §7.1): JSON, ARB and .strings values under a
 * key of one of these names stay as they are, at any depth. The settings screen (TASK-21) names the user's own.
 */
export const DEFAULT_UNTRANSLATED_KEYS: readonly string[] = [];

export interface TranslateRequest {
  text: string;
  format: Format;
  /**
   * The 翻訳しないキー of JSON, ARB and .strings, matched by the whole key name; the other formats
   * leave them unread.
   */
  untranslatedKeys: readonly string[];
  /** The language code the prompt names as the output's `lang`. */
  target: string;
  /** The source language, or null to leave it to the model (doc-1 §6.1's 判定なし). */
  source: string | null;
}

/** A 翻訳単位 whose translation 翻訳メモリ gave (doc-1 §9). */
export interface ReusedUnit {
  /** Its number among the 翻訳単位 of the text, as `retranslate` takes it. */
  unit: number;
  original: string;
  translation: string;
}

export interface Translated {
  outcome: Outcome;
  /** What `retranslate` names the translation by; null for one that was stopped. */
  id: number | null;
  reused: ReusedUnit[];
}

/**
 * What translating a 翻訳単位 again came to. "incomplete": the model cut the translation short or left
 * the original in it, so the earlier one stays.
 */
export type Retranslated =
  | { outcome: "done"; unit: string; translation: string }
  | { outcome: "stopped" | "incomplete" };

/** A change to the translation: text to add at the end, or the whole translation so far. */
type Update = ["append" | "replace", string];

/**
 * Translates through the engine (`translate` in `src-tauri/src/lib.rs`) 翻訳単位 by 翻訳単位,
 * handing the whole translation so far to `onText` each time it grows — or shrinks, when the
 * translation of a 翻訳単位 that started repeating itself is taken back (doc-1 §7.3). Waits for the
 * engine to start when it is stopped. Rejects with the engine's reason when the translation cannot
 * be made.
 */
export function translate(request: TranslateRequest, onText: (text: string) => void): Promise<Translated> {
  let text = "";
  const channel = new Channel<Update>();
  channel.onmessage = ([kind, part]) => {
    text = kind === "append" ? text + part : part;
    onText(text);
  };
  return invoke<Translated>("translate", { ...request, onUpdate: channel });
}

/**
 * The source language of `text` as PLaMo's language code, `"zh"` for Chinese, or null when it is
 * left undecided (`detect_language` in `src-tauri/src/lib.rs`, doc-1 §6.1).
 */
export function detectLanguage(text: string): Promise<string | null> {
  return invoke<string | null>("detect_language", { text });
}

/**
 * The format `text` is read as when the format selector leaves it to the app (`detect_format` in
 * `src-tauri/src/lib.rs`, doc-1 §7.2).
 */
export function detectFormat(text: string): Promise<Format> {
  return invoke<Format>("detect_format", { text });
}

/**
 * Has the model translate one 翻訳単位 of the translation `id` again, whatever 翻訳メモリ holds for it.
 * Resolves to its new translation and the whole translation with it in place. Rejects with the
 * engine's reason, or when a newer translation has been made since.
 */
export function retranslate(id: number, unit: number): Promise<Retranslated> {
  return invoke<Retranslated>("retranslate", { id, unit });
}

/** Stops the running translation, whose `translate` or `retranslate` then resolves to "stopped". */
export function stopTranslation(): Promise<void> {
  return invoke("stop_translation");
}
