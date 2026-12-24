import { emitTo } from "@tauri-apps/api/event";
import { t } from "./display-language.svelte";
import { listenWhileMounted, MAIN_WINDOW } from "./events";
import type { SelectOption } from "./ui/Select.svelte";

// The two colour axes (snz-design doc-7 §4.1, doc-1 §8.3), under the keys and values the script in
// index.html reads before the first paint. Both families carry a light and a dark side, so every
// pair is recorded and the mode's options never narrow (doc-7 §4.2).

const FAMILIES = ["standard", "solarized"] as const;
const MODES = ["light", "dark", "auto"] as const;

export function familyOptions(): SelectOption[] {
  return FAMILIES.map((value) => ({ value, label: t().settings.colorFamilies[value] }));
}

export function modeOptions(): SelectOption[] {
  return MODES.map((value) => ({ value, label: t().settings.colorModes[value] }));
}

export interface Appearance {
  family: string;
  mode: string;
}

/** doc-7 §4.4. */
export const INITIAL_APPEARANCE: Appearance = { family: "standard", mode: "auto" };

const FAMILY_KEY = "colorFamily";
const MODE_KEY = "colorMode";

/**
 * The stored choice as the screen draws it, and how the storage stood: `unrecorded` when it holds a
 * value this version does not have (doc-7 §5.1), `unreadable` when it threw (§5.2). Both draw the
 * initial choice, as index.html does.
 */
export interface StoredAppearance {
  appearance: Appearance;
  state: "read" | "unrecorded" | "unreadable";
  /** The stored values, for saying which one this version lacks. */
  stored: { family: string | null; mode: string | null };
}

const has = (recorded: readonly string[], value: string) => recorded.includes(value);

/** Reads the choice the way index.html does: a missing key is that axis's initial value (doc-7 §4.4). */
export function readAppearance(storage: Pick<Storage, "getItem">): StoredAppearance {
  let family: string | null;
  let mode: string | null;
  try {
    family = storage.getItem(FAMILY_KEY);
    mode = storage.getItem(MODE_KEY);
  } catch {
    return { appearance: INITIAL_APPEARANCE, state: "unreadable", stored: { family: null, mode: null } };
  }
  const appearance = { family: family ?? INITIAL_APPEARANCE.family, mode: mode ?? INITIAL_APPEARANCE.mode };
  if (!has(FAMILIES, appearance.family) || !has(MODES, appearance.mode)) {
    return { appearance: INITIAL_APPEARANCE, state: "unrecorded", stored: { family, mode } };
  }
  return { appearance, state: "read", stored: { family, mode } };
}

/**
 * Stores both axes; false when the storage threw (doc-7 §5.3). Both, even when one changed: with
 * the other holding a value this version lacks, storing one alone would leave the pair drawn as the
 * initial choice.
 */
export function writeAppearance(storage: Pick<Storage, "setItem">, appearance: Appearance): boolean {
  try {
    storage.setItem(FAMILY_KEY, appearance.family);
    storage.setItem(MODE_KEY, appearance.mode);
    return true;
  } catch {
    return false;
  }
}

/**
 * Whether saving writes the appearance: when the chosen one differs from the one drawn, or when an
 * earlier save drew it but could not store it — drawn, it no longer differs, and a retry would
 * otherwise report it saved while the next launch draws the old one.
 */
export function appearanceToStore(chosen: Appearance, shown: Appearance, unstored: boolean): boolean {
  return unstored || chosen.family !== shown.family || chosen.mode !== shown.mode;
}

declare global {
  interface Window {
    /** Set by the script in index.html. */
    tinyColorScheme?: { choose: (family: string, mode: string) => void };
  }
}

/** Draws `appearance` now, whether or not it could be stored (doc-7 §5.3). */
export function applyAppearance(appearance: Appearance): void {
  window.tinyColorScheme?.choose(appearance.family, appearance.mode);
}

const APPEARANCE_CHANGED_EVENT = "appearance-changed";

/**
 * Has the main window draw `appearance` too, as the settings window does on a save (doc-1 §8.3).
 * Told rather than left to localStorage's `storage` event, which never fires when the choice could
 * not be stored, though the choice is still drawn for this launch (doc-7 §5.3).
 */
export function tellAppearanceChanged(appearance: Appearance): Promise<void> {
  return emitTo(MAIN_WINDOW, APPEARANCE_CHANGED_EVENT, appearance);
}

/** Draws every appearance the settings window chose, until the returned function is called. */
export function followAppearance(): () => void {
  return listenWhileMounted<Appearance>(APPEARANCE_CHANGED_EVENT, applyAppearance);
}

const labelOf = (options: readonly SelectOption[], value: string) =>
  options.find((option) => option.value === value)?.label ?? value;

/** What the settings screen says about a stored choice it cannot draw, or null when there is nothing to say. */
export function appearanceNotice(stored: StoredAppearance): { level: "info" | "degraded"; words: string } | null {
  if (stored.state === "unreadable") {
    // doc-9 §7: 進行中の縮退, and not dismissible — closing it would hide that choices made now do not last.
    return {
      level: "degraded",
      words: t().settings.appearanceUnreadable,
    };
  }
  if (stored.state === "unrecorded") {
    const lacking = [stored.stored.family, stored.stored.mode].filter(
      (value, index): value is string =>
        value !== null && !has(index === 0 ? FAMILIES : MODES, value),
    );
    return {
      level: "info",
      words: t().settings.appearanceUnrecorded(
        lacking,
        labelOf(familyOptions(), INITIAL_APPEARANCE.family),
        labelOf(modeOptions(), INITIAL_APPEARANCE.mode),
      ),
    };
  }
  return null;
}
