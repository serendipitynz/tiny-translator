import { t } from "./display-language.svelte";
import type { UpdateState } from "./update";

/**
 * What the settings button marks on the main screen, now that the screen has no room above the panes
 * for notices (2026-12-08 owner decision): `alert` for something that keeps a feature from working,
 * `info` for something worth knowing. The details and what to do about them stay in the settings.
 */
export interface Indicator {
  level: "alert" | "info";
  /** Read aloud with the button and shown in its tooltip, since the mark itself carries no words. */
  words: string;
}

export function settingsIndicator(modelMissing: boolean, update: UpdateState): Indicator | null {
  const alerts: string[] = [];
  const infos: string[] = [];
  if (modelMissing) {
    alerts.push(t().indicator.noModel);
  }
  switch (update.phase) {
    case "available":
      infos.push(t().indicator.updateAvailable(update.version));
      break;
    case "downloading":
    case "installing":
      infos.push(t().indicator.updating(update.version));
      break;
    case "failed":
      alerts.push(t().indicator.updateFailed(update.version));
      break;
  }
  const words = [...alerts, ...infos];
  if (words.length === 0) {
    return null;
  }
  return { level: alerts.length > 0 ? "alert" : "info", words: t().indicator.join(words) };
}
