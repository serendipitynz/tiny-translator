type Keys = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "shiftKey" | "isComposing" | "keyCode">;

// Either modifier is taken on every OS, so neither has to be told apart by platform. Not while an IME
// is composing, whose Enter commits the text (snz-design doc-8 §5.6); WebKit reports that press as
// keyCode 229 without setting isComposing.
function isCommand(event: Keys): boolean {
  if (event.isComposing || event.keyCode === 229) {
    return false;
  }
  return event.ctrlKey || event.metaKey;
}

/** Whether a key press is Ctrl/Cmd+Enter, the translate shortcut (doc-1 §8.1). */
export function isTranslateShortcut(event: Keys): boolean {
  return isCommand(event) && event.key === "Enter";
}

/**
 * Whether a key press is Ctrl/Cmd+Shift+C, the shortcut that copies the translation (doc-1 §8.1).
 * Shift makes some engines report the key as "C", others as "c".
 */
export function isCopyTranslationShortcut(event: Keys): boolean {
  return isCommand(event) && event.shiftKey && event.key.toLowerCase() === "c";
}

/**
 * Whether a key press is Cmd+Q alone, which closes the window on macOS rather than ending the app
 * (doc-1 §5.1). The caller asks only on macOS: Ctrl+Q means nothing on Windows. Option+Cmd+Q, which
 * ends the app, belongs to the menu and never reaches here.
 *
 * The key is read by its letter, so a Latin layout that puts Q elsewhere still matches. Only when the
 * key is not a Latin letter — the Japanese IME in kana mode reports something else — is the physical
 * key asked instead, as macOS's own Cmd shortcuts fall back to the Latin layout there.
 */
export function isCloseWindowShortcut(event: Keys & Pick<KeyboardEvent, "altKey" | "code">): boolean {
  if (!event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) {
    return false;
  }
  const key = event.key.toLowerCase();
  return key === "q" || (!/^[a-z]$/.test(key) && event.code === "KeyQ");
}

/**
 * Whether a key press is Ctrl+, alone, which opens the settings screen on Windows (doc-1 §8.1). The
 * caller asks only off macOS, where Cmd+, belongs to the menu's Settings… and reaches the menu only
 * when the screen leaves it alone.
 *
 * Read as Cmd+Q is: by the character, else by the physical key when an IME reports no character.
 * Not while an IME is composing, which a jump to another screen would cut short.
 */
export function isOpenSettingsShortcut(event: Keys & Pick<KeyboardEvent, "altKey" | "code">): boolean {
  if (!event.ctrlKey || event.metaKey || event.altKey || event.shiftKey || event.isComposing) {
    return false;
  }
  return event.key === "," || (!/^[\x20-\x7e]$/.test(event.key) && event.code === "Comma");
}
