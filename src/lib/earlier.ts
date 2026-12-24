import type { ReusedUnit } from "./translate";

/** 以前の訳文 used in the translation on the screen: one 翻訳単位 that 翻訳メモリ gave (doc-1 §9). */
export interface EarlierUnit extends ReusedUnit {
  /** What translating it again did to it, or null when that has not been asked for. */
  again: "changed" | "same" | null;
}

export function earlierUnits(reused: readonly ReusedUnit[]): EarlierUnit[] {
  return reused.map((unit) => ({ ...unit, again: null }));
}

/** `units` once the one numbered `unit` was translated again as `translation`. */
export function translatedAgain(units: readonly EarlierUnit[], unit: number, translation: string): EarlierUnit[] {
  return units.map((earlier) =>
    earlier.unit === unit
      ? { ...earlier, translation, again: translation === earlier.translation ? "same" : "changed" }
      : earlier,
  );
}

/** 「以前の訳文: 3 件」, with how many of them were translated again since. */
export function earlierCountLabel(units: readonly EarlierUnit[]): string {
  const again = units.filter((unit) => unit.again !== null).length;
  const label = `以前の訳文: ${units.length} 件`;
  return again === 0 ? label : `${label} (訳し直し済み ${again} 件)`;
}

/** What a part says about having been translated again; the model gives the same text for the same prompt. */
export function againLabel(again: EarlierUnit["again"]): string | null {
  switch (again) {
    case "changed":
      return "訳し直しました";
    case "same":
      return "訳し直しましたが、同じ訳文になりました";
    default:
      return null;
  }
}
