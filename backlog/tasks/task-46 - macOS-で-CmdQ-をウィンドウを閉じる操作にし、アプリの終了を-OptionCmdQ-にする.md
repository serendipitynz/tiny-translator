---
id: TASK-46
title: macOS で Cmd+Q をウィンドウを閉じる操作にし、アプリの終了を Option+Cmd+Q にする
status: Done
assignee: []
created_date: '2026-12-20T01:53:37Z'
updated_date: '2026-12-20T04:30:36Z'
labels: []
dependencies: []
references:
  - backlog/tasks/task-40 - ウィンドウを閉じてもアプリを動かし続ける常駐を作る.md
  - backlog/tasks/task-44 - macOS-で常駐中に-Dock-からアイコンを消す設定を作る.md
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
macOS では今、Cmd+Q でアプリが終了し、常駐 (TASK-40) 中の 2 回コピーでの翻訳も止まる。オーナーの要望 (2026-12-20) で、macOS では Cmd+Q を Cmd+W と同じ「ウィンドウを閉じる」操作にし、アプリの終了は Option+Cmd+Q に移す (起票時は Cmd+Shift+Q だったが、macOS がログアウト用に確保していてアプリのメニューに付けられないため、2026-12-20 のオーナー判断で Option+Cmd+Q に改めた。doc-1 §5.1)。Cmd+Q を押した利用者が終了できないと戸惑わないよう、終了の方法を知らせるダイアログを出し、そのダイアログには「今後表示しない」チェックボックスを付ける。いったん「今後表示しない」にしても、設定から再び表示されるように戻せるようにする。ダイアログの文言はオーナー指定で「アプリを終了させるには Option+Cmd+Q を押すか、Dock のメニューの「終了」を選択してください」。常駐が無効のときは今も Cmd+W でウィンドウを閉じるとアプリが終了するので、Cmd+Q も結果としてアプリを終了させる。このときはダイアログを出さずにすぐ閉じる (2026-12-20 オーナー判断)。Dock にアイコンを出さない常駐 (TASK-44) の「開き直してから Cmd+Q で終了する」案内 (doc-1 §5.1) も Option+Cmd+Q に変わる。Windows は Cmd+Q に当たるキーを持たず終了の入口も違うので対象外とする。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 macOS で Cmd+Q を押すと、Cmd+W と同じくウィンドウを閉じる (常駐が有効なら常駐し、無効ならアプリが終了する)
- [x] #2 macOS で Option+Cmd+Q を押すと、常駐の設定にかかわらずアプリが終了し、翻訳エンジンも終了する
- [x] #3 Dock のメニューの「終了」では、今までどおりダイアログを出さずにアプリが終了する
- [x] #4 常駐が有効なときに Cmd+Q を押すと、指定の文言のダイアログが「今後表示しない」チェックボックス付きで出る (常駐が無効のときは出さずに閉じる)
- [x] #5 「今後表示しない」をチェックしてダイアログを閉じると、次から Cmd+Q でダイアログが出ない。この状態はアプリを再起動しても保たれる
- [x] #6 設定画面の「起動と終了」に macOS で常駐が有効なときだけ「Cmd+Q を押したときの注意を表示する」があり、既定は有効で、「今後表示しない」をチェックすると無効になり、有効に戻して保存すると再びダイアログが出る
- [x] #7 macOS のアプリのメニューの「終了」に Option+Cmd+Q が表示される
- [x] #8 設定画面の説明文と doc-1 §5・§5.1・§8.1 の終了の方法を Option+Cmd+Q に改めている
- [x] #9 Windows では動作が変わらない
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
着手時の決定 (2026-12-20 オーナー): 常駐が無効のときは Cmd+Q でダイアログを出さず、Cmd+W と同じくすぐ閉じる (アプリが終了する)。ダイアログは常駐が有効なときだけ出す。

1. macOS だけ、Tauri の既定メニューと同じ並びのメニューを自前で組み、アプリのメニューの終了を PredefinedMenuItem::quit (Cmd+Q 固定) から Cmd+Shift+Q の項目 (app.exit) に替える。メニューに Cmd+Q を持つ項目を置かないので、Cmd+Q は画面の keydown に届く。Dock のメニューの「終了」は Apple イベントで届くのでメニューと関係なく今までどおり終了する
2. 画面で macOS の Cmd+Q を capture で受け (モーダルの stopPropagation より前)、常駐が有効かつ注意が有効ならダイアログを出し、閉じたらウィンドウを閉じる (getCurrentWindow().close() → CloseRequested → 既存の常駐の経路)。それ以外はすぐ閉じる。capability に core:window:allow-close を足す
3. settings.json に cmdQNotice (既定 true) を足す。ダイアログの「今後表示しない」は、この項目だけを false にして保存する専用のコマンドで書く (設定画面の下書きを経由しない)
4. 設定画面の「起動と終了」に、macOS で常駐が有効なときだけ「Cmd+Q を押したときの注意を表示する」を出す (Dock の設定と同じ出し方)
5. 設定画面の説明文と doc-1 §5.1・§8.1 (と §5 の終了) を Cmd+Shift+Q に改める
6. cargo test / clippy / pnpm test / lint / check、macOS でビルドして Cmd+Q・メニュー・Dock の終了を確かめる

変更 (2026-12-20 オーナー判断): Cmd+Shift+Q は macOS がログアウト用に確保していてメニューの項目から外されるため、終了のキーを Option+Cmd+Q にした。1・5 の Cmd+Shift+Q は Option+Cmd+Q と読み替える
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 終了のキーは起票時の Cmd+Shift+Q から Option+Cmd+Q に改めた (2026-12-20 オーナー判断)。Cmd+Shift+Q をメニューの項目に付けると、macOS 26.7.3 はメニューに表示せず、アクセシビリティの AXMenuItemCmdChar も空になった。同じ項目に Cmd+Shift+K を付けると表示されたので、macOS がログアウト用に確保したキーを外していると判断した。押すとログアウトに渡ると見て、Cmd+Shift+Q を押す確認はしていない。
- 常駐が無効のときは Cmd+Q でダイアログを出さずにすぐ閉じる (アプリが終了する)。着手時にオーナーが決めた。そのため設定画面の「Cmd+Q を押したときの注意を表示する」も、Dock の設定と同じく macOS で常駐が有効なときだけ出し、AC #4・#6 をその形に合わせて書き改めた。
- Cmd+Q はメニューの項目では受けず、画面の keydown を capture で受ける。メニューに Cmd+Q の項目を置くと「Close Window」(Cmd+W) と同じ働きの項目が 2 つ並び、隠した項目はキーを受けない。ダイアログは画面に描くので、受けるのも画面にした。capture にしたのは、モーダルが裏へキーを渡さないため。Cmd+W はモーダルの上でもウィンドウを閉じるので、それに揃えた。
- 日本語入力がかなのときは event.key が q にならず、最初の実装では反応しなかった (実機で見つけた)。キーが英字でないときだけ event.code (KeyQ) で判定する。英字のときは文字で判定するので、Q の位置が違う配列でも Q で受ける。
- 「今後表示しない」は cmd_q_notice_off コマンドでこの 1 項目だけを書く。設定画面の下書きを通すと、ほかの未保存の値まで書いてしまうため。ただし、設定画面を開いたまま (下書きに cmdQNotice=true が残ったまま) ダイアログで「今後表示しない」を選び、その後で設定画面を保存すると true に戻る。起きる条件が狭いので手当てしていない。
- macOS のメニューは Tauri の既定 (Menu::default) と同じ並びを menu.rs で組み直した。既定を組んでから終了の項目を位置や名前で探して差し替える形は、Tauri が既定を変えたときに黙って壊れるので採らなかった。

確認 (MacBook Air M2、macOS 26.7.3、pnpm tauri build --bundles app、キーは System Events から送った。結果の詳細は doc-1 §5.1 に記録):
- #1: 常駐が有効なら Cmd+Q → ダイアログ → OK か Escape でウィンドウが隠れ、プロセスは残り llama-server が終了した。常駐が無効なら Cmd+Q でアプリと llama-server が終了した。
- #2・#7: メニューの「Quit tiny-translator」に ⌥⌘Q が出た (AXMenuItemCmdChar=Q、AXMenuItemCmdModifiers=2)。常駐が有効なまま、Option+Cmd+Q を押しても項目をクリックしても、アプリと llama-server が終了した。
- #3: ウィンドウを出し、常駐と注意を有効にした状態で終了の Apple イベント (Dock の「終了」と同じ) を送ると、ダイアログを出さずにアプリと llama-server が終了した。
- #4: 指定の文言 (キーを Option+Cmd+Q にしたもの) と「今後表示しない」のダイアログが出た (スクリーンショットで確認)。日本語入力がかなでも、設定画面を開いたままでも出た。
- #5: 「今後表示しない」をチェックして閉じると settings.json に "cmdQNotice": false が書かれ、開き直しても、false の settings.json で起動し直しても、Cmd+Q でダイアログを出さずに閉じた。
- #6: 設定画面のチェックボックスは外れた状態で出て、チェックして保存すると "cmdQNotice": true になり、Cmd+Q で再びダイアログが出た。
- #8: 設定画面の 2 つの説明文と doc-1 §5.1・§8.1・§8.5 を改めた。
- cargo test (270 件)、cargo clippy、cargo fmt --check、pnpm test (118 件)、pnpm check、pnpm lint が通った。

確かめていないこと:
- #9 (Windows): Windows には手を入れていない (メニューは cfg(target_os = "macos")、Cmd+Q の処理は画面で macOS のときだけ動く) が、Windows では動かしていない。x86_64-pc-windows-msvc の cargo clippy は ring のビルドに C ヘッダが無く通せなかった。オーナーの Windows での確認待ち。
- 手で押したキー、Dock のメニューを手で開いての「終了」。

PR#40 のレビュー 1 回目 (Codex) の [P2] に対応した: 上のメモで「起きる条件が狭いので手当てしていない」とした件 (設定画面を開いたまま「今後表示しない」を選び、後で設定画面を保存すると true に戻る) は、具体的な再現手順があり反論できないので直した。画面が持つ cmdQNotice の現在値を設定画面に渡し、基準 (saved) と違えば、基準と下書きの cmdQNotice だけをその値に合わせる (followCmdQNotice、テスト付き)。ほかの項目の未保存の編集は残る。実機で、設定画面を開いたまま「今後表示しない」を選ぶと開き直した設定画面のチェックが外れ、別の項目 (起動時のクリップボード翻訳) を変えて保存しても cmdQNotice が false のままだった。pnpm test は 120 件通った。

AC #9: オーナーが Windows で確かめ、動作が変わっていないことを確認した (2026-12-20)。
<!-- SECTION:NOTES:END -->
