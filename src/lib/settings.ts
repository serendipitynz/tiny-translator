import { invoke } from "@tauri-apps/api/core";
import { emitTo } from "@tauri-apps/api/event";
import { t } from "./display-language.svelte";
import type { EngineState } from "./engine";
import { listenWhileMounted, MAIN_WINDOW } from "./events";
import { DEFAULT_PRIORITIES, isListedLanguage, type Priorities } from "./languages";
import type { SelectOption } from "./ui/Select.svelte";

/** What `settings_get` and `settings_save` carry (`src-tauri/src/settings.rs`). */
export interface Settings {
  /** 第一優先言語 and 第二優先言語, as the codes the selectors list (doc-1 §6.4). */
  firstLanguage: string;
  secondLanguage: string;
  /** 自動解放までの時間 in minutes; 0 never releases (doc-1 §4.5). */
  idleReleaseMinutes: number;
  /** The GGUF's file name in the models directory, or null for the default choice (doc-1 §10). */
  model: string | null;
  /** Whether 起動時のクリップボード翻訳 runs (doc-1 §6.3). */
  launchClipboard: boolean;
  /** The 翻訳しないキー of JSON, ARB and .strings (doc-1 §7.1). */
  untranslatedKeys: string[];
  /** Whether 翻訳メモリ is used (doc-1 §9). */
  translationMemory: boolean;
  /** Whether the app asks for a newer version at launch (doc-1 §14). */
  updateCheck: boolean;
  /** Whether closing the window leaves the app running in the background (常駐, doc-1 §5). */
  runInBackground: boolean;
  /** Whether copying twice in quick succession in any app translates what was copied (doc-1 §6.5). */
  doubleCopy: boolean;
  /** Whether the Dock drops the app's icon while 常駐 keeps the window hidden, on macOS (doc-1 §5.1). */
  hideDockIcon: boolean;
  /** Whether Cmd+Q, which closes the window on macOS, tells how to end the app while 常駐 is on (doc-1 §5.1). */
  cmdQNotice: boolean;
  /** 表示言語 (doc-1 §8.6): "ja", "en", or "auto" for the OS's. */
  displayLanguage: string;
}

/** How `settings.json` stood when it was read at launch, or after the last save. */
export type FileState =
  | { state: "read" }
  | { state: "missing" }
  | { state: "moved"; path: string; reason: string }
  | { state: "unmovable"; reason: string }
  | { state: "newer"; version: number };

export interface LoadedSettings {
  settings: Settings;
  file: FileState;
}

export function loadSettings(): Promise<LoadedSettings> {
  return invoke<LoadedSettings>("settings_get");
}

/**
 * Puts `settings` into effect and saves them. Rejects with the reason when they could not be saved;
 * they are in effect for this launch all the same (snz-design doc-7 §5.3).
 */
export function saveSettings(settings: Settings): Promise<void> {
  return invoke("settings_save", { settings });
}

/**
 * Turns off the notice Cmd+Q shows, and saves that alone. Rejects with the reason when it could not be
 * saved; it is off for this launch all the same.
 */
export function turnOffCmdQNotice(): Promise<void> {
  return invoke("cmd_q_notice_off");
}

/** The OS the app runs on, as Rust's `std::env::consts::OS` names it ("macos", "windows"). */
export function platform(): Promise<string> {
  return invoke<string>("platform");
}

/**
 * Calls `onOpen` whenever the macOS menu's Settings… is chosen (doc-1 §8.5), the window already
 * brought to the front. Returns the function that stops listening.
 */
export function onOpenSettings(onOpen: () => void): () => void {
  return listenWhileMounted<null>("open-settings", () => onOpen());
}

/** The label `src-tauri/src/settings_window.rs` gives the settings window (doc-1 §8.5). */
export const SETTINGS_WINDOW = "settings";

const SETTINGS_SAVED_EVENT = "settings-saved";

/** Opens the settings window, or brings the one already open to the front. */
export function openSettingsWindow(): Promise<void> {
  return invoke("settings_open");
}

/**
 * Calls `onChange` with the settings in effect whenever any window changes them: a save in the
 * settings window, or the Cmd+Q notice's 今後表示しない (doc-1 §5.1). Returns the function that stops
 * listening.
 */
export function onSettingsChanged(onChange: (settings: Settings) => void): () => void {
  return listenWhileMounted<Settings>("settings-changed", onChange);
}

/** Tells the main window the settings window saved and is closing, so it says so (doc-1 §8.5). */
export function tellSettingsSaved(): Promise<void> {
  return emitTo(MAIN_WINDOW, SETTINGS_SAVED_EVENT);
}

export function onSettingsSaved(onSaved: () => void): () => void {
  return listenWhileMounted<null>(SETTINGS_SAVED_EVENT, () => onSaved());
}

/** Calls `onClosed` whenever the settings window has gone, however it was closed. */
export function onSettingsClosed(onClosed: () => void): () => void {
  return listenWhileMounted<null>("settings-closed", () => onClosed());
}

export interface ModelFile {
  name: string;
  bytes: number;
}

export interface Models {
  /** The models directory (doc-1 §10). */
  dir: string;
  models: ModelFile[];
  /** The GGUF the engine loads on its next start, or null when the directory has none. */
  chosen: string | null;
}

export function listModels(): Promise<Models> {
  return invoke<Models>("models_list");
}

/** The engine's memory use in bytes while it runs, or null (doc-1 §4.5). */
export function engineMemory(): Promise<number | null> {
  return invoke<number | null>("engine_memory");
}

/**
 * The priorities translations use. A stored code the selectors do not list (a file edited by hand)
 * is read as its default, the way the colour axes are (doc-7 §5.1).
 */
export function priorities(settings: Settings): Priorities {
  const read = {
    first: isListedLanguage(settings.firstLanguage) ? settings.firstLanguage : DEFAULT_PRIORITIES.first,
    second: isListedLanguage(settings.secondLanguage) ? settings.secondLanguage : DEFAULT_PRIORITIES.second,
  };
  // One default standing in for the other's unlisted code can make the two the same language,
  // which would translate text in it into itself.
  return read.first === read.second ? DEFAULT_PRIORITIES : read;
}

/** The 翻訳しないキー field's text: one key per line. */
export function keysToText(keys: readonly string[]): string {
  return keys.join("\n");
}

/**
 * The keys a 翻訳しないキー field names: one per line, without the spaces around it, blank lines and
 * repeats dropped. Trimmed because a space typed after a key would otherwise make it match nothing,
 * and a JSON key that starts or ends with a space is rarer than that slip.
 */
export function keysFromText(text: string): string[] {
  const keys = text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "");
  return [...new Set(keys)];
}

const IDLE_RELEASE_CHOICES = [1, 3, 5, 10, 15, 30, 60, 0];

export function idleReleaseLabel(minutes: number): string {
  return minutes === 0 ? t().settings.neverRelease : t().settings.minutes(minutes);
}

/** The choices for 表示言語. Each language is named in itself, for whoever cannot read the one shown now. */
export function displayLanguageOptions(): SelectOption[] {
  return [
    { value: "auto", label: t().settings.followOs },
    { value: "ja", label: "日本語" },
    { value: "en", label: "English" },
  ];
}

/** The choices for 自動解放までの時間, with a stored value outside them kept as one more. */
export function idleReleaseOptions(current: number): SelectOption[] {
  const minutes = IDLE_RELEASE_CHOICES.includes(current) ? IDLE_RELEASE_CHOICES : [...IDLE_RELEASE_CHOICES, current];
  return minutes.map((value) => ({
    value: String(value),
    label: value === 10 ? t().settings.byDefault(idleReleaseLabel(value)) : idleReleaseLabel(value),
  }));
}

/** "約 1.8 GB": a size to read at a glance, which is all a 目安 needs. */
export function sizeLabel(bytes: number): string {
  const gib = bytes / 1024 ** 3;
  if (gib >= 1) {
    return t().settings.size(`${gib.toFixed(1)} GB`);
  }
  return t().settings.size(`${Math.max(1, Math.round(bytes / 1024 ** 2))} MB`);
}

/**
 * The model selector's choices: each GGUF with its size, which is roughly what the engine takes in
 * memory (doc-1 §4.5). A stored choice that is no longer in the directory stays listed and says so,
 * so the selector does not quietly show another model as the one saved.
 */
export function modelOptions(models: readonly ModelFile[], selected: string | null): SelectOption[] {
  const options = models.map((model) => ({ value: model.name, label: `${model.name} (${sizeLabel(model.bytes)})` }));
  if (selected !== null && !models.some((model) => model.name === selected)) {
    options.push({ value: selected, label: t().settings.modelNotFound(selected) });
  }
  return options;
}

export function engineStateLabel(state: EngineState): string {
  return t().settings.engineStates[state];
}

export function sameSettings(a: Settings, b: Settings): boolean {
  return (
    a.firstLanguage === b.firstLanguage &&
    a.secondLanguage === b.secondLanguage &&
    a.idleReleaseMinutes === b.idleReleaseMinutes &&
    a.model === b.model &&
    a.launchClipboard === b.launchClipboard &&
    a.translationMemory === b.translationMemory &&
    a.updateCheck === b.updateCheck &&
    a.runInBackground === b.runInBackground &&
    a.doubleCopy === b.doubleCopy &&
    a.hideDockIcon === b.hideDockIcon &&
    a.cmdQNotice === b.cmdQNotice &&
    a.displayLanguage === b.displayLanguage &&
    a.untranslatedKeys.length === b.untranslatedKeys.length &&
    a.untranslatedKeys.every((key, index) => key === b.untranslatedKeys[index])
  );
}

/**
 * Brings the settings screen's saved baseline and its draft to the Cmd+Q notice setting in effect. The
 * notice's 今後表示しない turns the setting off while the screen may be open; without this, saving the
 * screen for any other change would write its stale value back. Only this field moves, so the other
 * unsaved edits stay. A draft the user had already changed holds the new value anyway, the field being
 * a yes or no that moved away from the baseline.
 */
export function followCmdQNotice(
  saved: Settings,
  draft: boolean,
  inEffect: boolean,
): { saved: Settings; draft: boolean } {
  if (saved.cmdQNotice === inEffect) {
    return { saved, draft };
  }
  return { saved: { ...saved, cmdQNotice: inEffect }, draft: inEffect };
}

/** Why the settings cannot be saved as they stand, or null when they can. */
export function saveBlocker(settings: Settings): string | null {
  if (settings.firstLanguage === settings.secondLanguage) {
    // 優先順位による翻訳先の決定 (doc-1 §6.2) would translate a text in the first language into itself.
    return t().settings.samePriorities;
  }
  return null;
}

/** What the settings screen says about how `settings.json` stood, or null when there is nothing to say. */
export function fileNotice(file: FileState): { level: "info" | "degraded"; words: string } | null {
  switch (file.state) {
    case "moved":
      return {
        level: "info",
        words: t().settings.fileMoved(file.path),
      };
    case "unmovable":
      return {
        level: "degraded",
        words: t().settings.fileUnmovable(file.reason),
      };
    case "newer":
      return {
        level: "degraded",
        words: t().settings.fileNewer,
      };
    default:
      return null;
  }
}

/** What the settings screen says about stored languages the selectors do not list, or null. */
export function languageNotice(settings: Settings): string | null {
  const unlisted = [settings.firstLanguage, settings.secondLanguage].filter((code) => !isListedLanguage(code));
  if (unlisted.length === 0) {
    return null;
  }
  return t().settings.unlistedLanguages(unlisted);
}
