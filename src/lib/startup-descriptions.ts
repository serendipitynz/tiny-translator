import { t } from "./display-language.svelte";

/** What the settings screen's 起動と終了 tells of 2 回コピー and 常駐. */
export interface StartupDescriptions {
  doubleCopy: string;
  runInBackground: string;
}

/**
 * The descriptions for the OS the app runs on alone: the user has one in front of them, and the
 * other's keys and icons would only be more to read (TASK-48). Anything but macOS is told the
 * Windows ways, the only other OS the app ships for.
 */
export function startupDescriptions(macos: boolean): StartupDescriptions {
  return macos ? t().settings.startupMacos : t().settings.startupWindows;
}
