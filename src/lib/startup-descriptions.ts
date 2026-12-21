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
  if (macos) {
    return {
      doubleCopy:
        "ほかのアプリで文を選んで Cmd+C を素早く 2 回押すと、ウィンドウを前面に出してその文を原文に入れて翻訳します。ウィンドウを閉じた後も使うには、常駐を有効にしてください。",
      runInBackground:
        "ウィンドウを閉じてもアプリを終了せず、翻訳エンジンだけを終了してメモリを返します。Dock のアイコンから開き直せます。アプリを終了するには、Option+Cmd+Q か Dock のメニューの「終了」を使います。",
    };
  }
  return {
    doubleCopy:
      "ほかのアプリで文を選んで Ctrl+C を素早く 2 回押すと、ウィンドウを前面に出してその文を原文に入れて翻訳します。ウィンドウを閉じた後も使うには、常駐を有効にしてください。",
    runInBackground:
      "ウィンドウを閉じてもアプリを終了せず、翻訳エンジンだけを終了してメモリを返します。通知領域のアイコンから開き直せます。アプリを終了するには、通知領域のアイコンのメニューの「終了」を使います。",
  };
}
