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
    alerts.push("翻訳に使うモデルがありません。設定から入手できます");
  }
  switch (update.phase) {
    case "available":
      infos.push(`新しいバージョン ${update.version} があります。設定から更新できます`);
      break;
    case "downloading":
    case "installing":
      infos.push(`新しいバージョン ${update.version} に更新しています`);
      break;
    case "failed":
      alerts.push(`新しいバージョン ${update.version} に更新できませんでした。詳しくは設定にあります`);
      break;
  }
  const words = [...alerts, ...infos];
  if (words.length === 0) {
    return null;
  }
  return { level: alerts.length > 0 ? "alert" : "info", words: words.join("。") };
}
