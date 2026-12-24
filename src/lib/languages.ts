import { displayLanguage, t } from "./display-language.svelte";
import type { SelectOption } from "./ui/Select.svelte";

/** The value of either direction selector that leaves the choice to the app (doc-1 §6.1, §6.2). */
export const AUTO = "auto";

/**
 * What `detect_language` answers for Chinese (`src-tauri/src/language.rs`): whatlang does not tell
 * simplified from traditional, so it names neither of PLaMo's `zh-hans` and `zh-hant`.
 */
export const CHINESE = "zh";

// The 53 languages PLaMo 3 Translate translates, by the codes its model card gives the prompt's
// `lang` (doc-1 §6.4). The ones §6.1 measured detection on come first, in this order in every
// display language.
const MEASURED = ["ja", "en", "zh-hans", "zh-hant", "ko"] as const;
const OTHERS = [
  "az", "ar", "hy", "it", "id", "uz", "ur", "et", "nl", "kk", "ca", "gu", "km", "hr", "jv", "ka", "si", "es",
  "sk", "sl", "sw", "ceb", "sr", "th", "tl", "ta", "te", "de", "ne", "eu", "hu", "pa", "hi", "fr", "bg", "vi",
  "he", "be", "fa", "bn", "pl", "mr", "ml", "ms", "my", "lv", "lt", "ru",
] as const;

export type LanguageCode = (typeof MEASURED)[number] | (typeof OTHERS)[number];

const CODES: readonly string[] = [...MEASURED, ...OTHERS];

/**
 * The 53 languages alone, for a selector that offers no 自動 (the settings screen's priorities). Past
 * the measured five they follow the display language's own order: 五十音 or alphabetical.
 */
export function languageOptions(): SelectOption[] {
  const option = (value: LanguageCode) => ({ value, label: t().languages[value] });
  const others = OTHERS.map(option).sort((a, b) => a.label.localeCompare(b.label, displayLanguage()));
  return [...MEASURED.map(option), ...others];
}

/** Whether `code` is one of the 53 the selectors list. */
export function isListedLanguage(code: string): code is LanguageCode {
  return CODES.includes(code);
}

export function sourceOptions(): SelectOption[] {
  return [{ value: AUTO, label: t().autoSource }, ...languageOptions()];
}

export function targetOptions(): SelectOption[] {
  return [{ value: AUTO, label: t().autoTarget }, ...languageOptions()];
}

/** 第一優先言語と第二優先言語 (doc-1 §6.2). */
export interface Priorities {
  first: string;
  second: string;
}

/** doc-1 §6.2's defaults, which the settings screen (TASK-21) starts from. */
export const DEFAULT_PRIORITIES: Priorities = { first: "ja", second: "en" };

/** The language's name on the screen, for a code the selectors list or [`CHINESE`]. */
export function languageName(code: string): string {
  if (code === CHINESE) {
    return t().chinese;
  }
  return isListedLanguage(code) ? t().languages[code] : code;
}

/** Whether a source language is `language`; detected Chinese is both kinds of written Chinese. */
function isLanguage(source: string, language: string): boolean {
  return source === language || (source === CHINESE && language.startsWith("zh-"));
}

/**
 * The source language of the translation: the source selector's choice, or, when it is automatic,
 * the detected one — null when detection left it undecided (doc-1 §6.1's 判定なし).
 */
export function sourceLanguage(selected: string, detected: string | null): string | null {
  return selected === AUTO ? detected : selected;
}

/**
 * The target language: the target selector's choice, or, when it is automatic, the second
 * priority for a source in the first priority and the first priority otherwise — an undecided
 * source included (doc-1 §6.2).
 */
export function targetLanguage(selected: string, source: string | null, priorities: Priorities): string {
  if (selected !== AUTO) {
    return selected;
  }
  return source !== null && isLanguage(source, priorities.first) ? priorities.second : priorities.first;
}

/**
 * The languages the prompt names. Detected Chinese is left out, as an undecided source is: PLaMo
 * needs to be told which written Chinese it is, and the model detects that itself.
 */
export function promptLanguages(
  sourceSelected: string,
  targetSelected: string,
  detected: string | null,
  priorities: Priorities,
): { source: string | null; target: string } {
  const source = sourceLanguage(sourceSelected, detected);
  return {
    source: source === CHINESE ? null : source,
    target: targetLanguage(targetSelected, source, priorities),
  };
}

/** What the screen says about the detected source language: 「判定: 英語」, or 「判定: 不明」 for 判定なし. */
export function detectionLabel(detected: string | null): string {
  return t().detected(detected === null ? null : languageName(detected));
}
