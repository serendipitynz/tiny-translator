import { t } from "./display-language.svelte";

// Why each main-screen action cannot run right now, or null when it can. A disabled control must
// carry its reason in words (snz-design doc-8 §5.4), so the reason is what disables it.

export function translateBlocker(source: string): string | null {
  return source.trim() === "" ? t().blockers.emptySource : null;
}

export function copyBlocker(text: string, what: "source" | "translation"): string | null {
  if (text !== "") {
    return null;
  }
  return what === "source" ? t().blockers.noSourceToCopy : t().blockers.noTranslationToCopy;
}

export function clearBlocker(source: string): string | null {
  return source === "" ? t().blockers.sourceAlreadyEmpty : null;
}

export function stopBlocker(translating: boolean): string | null {
  return translating ? null : t().blockers.notTranslating;
}

export function swapBlocker(translating: boolean): string | null {
  return translating ? t().blockers.swapWhileTranslating : null;
}
