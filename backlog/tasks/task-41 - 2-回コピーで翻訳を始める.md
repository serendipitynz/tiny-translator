---
id: TASK-41
title: 2 回コピーで翻訳を始める
status: In Review
assignee: []
created_date: '2026-12-07T22:51:59Z'
updated_date: '2026-12-08T12:51:46Z'
labels: []
dependencies:
  - TASK-40
references:
  - https://github.com/tanakh/plamo-translate-desktop
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
起動時のクリップボード翻訳 (doc-1 §6.3) で訳すには、コピーした後にアプリを起動し直す (または Dock から開き直す) 操作が要る。どのアプリでもテキストを選んで Cmd+C (Windows では Ctrl+C) を素早く 2 回押せば、ウィンドウが前面に出てその文を訳すようにしたい (2026-12-08 オーナー要望。tanakh/plamo-translate-desktop 0.6.0 の「2 回コピーで翻訳する」と同じ操作)。キーボードではなくクリップボードの変化を見れば、アクセシビリティなどの権限は要らない。plamo-translate-desktop は、macOS では `NSPasteboard` の `changeCount` を 40 ms ごとに読み、Windows では `AddClipboardFormatListener` の通知を受け、500 ms 以内に 2 回変わったときだけ中身を読む (`crates/desktop/src/clipboard.rs`)。`changeCount` を読むだけならペーストの確認は出ないが、中身を読むと出うる。2 回コピーでの読み取りを、§6.3 の起動時と同じく `accessBehavior` が `AlwaysAllow` のときだけにするか、[貼り付け] ボタンと同じく常に読むかは、着手時にオーナー判断を得る。ウィンドウを閉じた後も監視を続けるには常駐 (TASK-40) が要る。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 設定で有効にすると、他のアプリで Cmd+C (Windows では Ctrl+C) を素早く 2 回押したとき、ウィンドウが前面に出て、クリップボードの文を原文欄に入れて翻訳を始める
- [x] #2 1 回だけのコピー、間隔の空いた 2 回のコピー、アプリ自身のコピーボタンによる書き込みでは翻訳を始めない
- [x] #3 前回訳した文と同じ文でも、2 回コピーされれば訳す
- [x] #4 翻訳エンジンが解放されているときは起動してから訳し、テキスト以外を 2 回コピーしたときは何もしない
- [x] #5 2 回とみなす間隔、監視の方式、macOS で accessBehavior ごとに読むかどうかを doc-1 §6 に書き、macOS と Windows の実機で確かめている
- [x] #6 2 回コピーの判定 (間隔の境界、1 回のコピーでクリップボードが複数回変わるアプリ、3 回目のコピー) をテストで確かめている
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 着手時の判断 (2026-12-09 オーナー判断): macOS では accessBehavior が AlwaysAllow のときだけ読み、それ以外ではウィンドウを前面に出して原文欄に許可の案内を出す。設定 doubleCopy は既定で無効にし、設定画面の「起動と終了」で起動時のクリップボード翻訳の下に置く
2. Rust の clipboard.rs に 2 回コピーの判定 (DoubleCopy: 500 ms 以内の 2 回、60 ms 以内の変化は同じコピー、発火後の 3 回目は新しいコピー) を純粋な状態機械として置き、テストする
3. 監視は両 OS とも 40 ms ごとにクリップボードの変更番号を読むスレッドにする (macOS は NSPasteboard の changeCount、Windows は user32 の GetClipboardSequenceNumber を extern で呼ぶ。新しい crate は足さない)。設定が有効な間だけスレッドを動かし、保存で起動・停止する
4. アプリ自身の書き込み (copy_text) は書き込みと番号の記録を同じロックの中で行い、その番号への変化を数えない。メインウィンドウにフォーカスがある間の変化も数えない
5. 発火したらテキストを読み (テキスト以外・空白だけなら何もしない)、launched_again と同じくウィンドウを出し、隠れていたらエンジンを起動して、画面へ double-copy イベントで文を渡す。画面は原文を置き換えて翻訳する。LaunchMemory には記録するが、同じ文でも訳す
6. 設定 (Rust・TS・設定画面) を足し、doc-1 §1・§6 に方式と実測を書く。macOS と Windows の実機で確かめる

7. (2026-12-09 Windows 実機で追加) Windows では Tauri の set_focus をやめ、メインスレッドの入力を前面のアプリのスレッドへ AttachThreadInput で一時的につないで SetForegroundWindow を呼ぶ (src-tauri/src/foreground.rs)。それでも前面に出なければタスクバーのボタンを点滅させる。2 回目の起動と通知領域のアイコンでも同じ方法を使う
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
着手時の判断 (2026-12-09 オーナー判断): macOS では accessBehavior が AlwaysAllow のときだけ読み、それ以外ではウィンドウを前面に出して下の行の失敗の表示で許可の案内を出す。設定 doubleCopy は既定で無効にし、設定画面の「起動と終了」で起動時のクリップボード翻訳の下に置く。

実装 (src-tauri/src/double_copy.rs と lib.rs):
- 判定は plamo-translate-desktop (Apache-2.0) と同じ値 (500 ms 以内の 2 回、60 ms 未満の変化は同じコピー、発火後は新しい 1 回目) で、コードは書き直した。
- Windows も AddClipboardFormatListener ではなく GetClipboardSequenceNumber のポーリングにした。通知には専用のウィンドウとメッセージループが要るが、変更番号はポーリングで同じように読めるので、macOS と同じ形にした。user32 の関数を 1 つ extern で宣言し、crate は足していない。
- アプリ自身の書き込み (copy_text) は、書き込みと変更番号の記録を同じロックの中で行って除く。メインウィンドウにフォーカスがある間の変化も除く。アプリの中で原文を選んで 2 回コピーしたとき原文が置き換わらないようにするためで、AC にはないが doc-1 §6.5 に書いた。
- 監視スレッドはフォーカスを問い合わせる前にロックを放す。is_focused はメインスレッドを待ち、同期コマンドの copy_text はメインスレッドで同じロックを待つので、持ったままだとデッドロックする。
- 2 回コピーで訳した文も launch-clipboard のハッシュに記録し、次の起動で同じ文をもう一度訳さないようにした。

確かめたこと:
- cargo test 270 件 (double_copy の 11 件を含む)、cargo clippy --all-targets、pnpm test 114 件、pnpm run check、pnpm run lint がすべて通った。Windows 向けの cargo check は、ring の C コードに Windows のヘッダーが要るため macOS からは通せなかった。
- macOS 26.7.3 (MacBook Air M2) で、ビルドした .app を使い、pbcopy と TextEdit での実際の Cmd+C で確かめた (結果は doc-1 §6.5 の macOS での確認と実測)。AC #1〜#4 の macOS 側の根拠。CPU は監視中 0.12 秒/分、停止中 0.02 秒/分。
- 確かめていないこと: accessBehavior が AlwaysAllow 以外のときの案内 (システムで確認の開発者プレビューを有効にする必要がある)。Windows での動作全般 (AC #5 の残り)。特に Windows では、バックグラウンドのプロセスから set_focus でウィンドウを前面に出せるか (フォアグラウンドのロック) と、1 回のコピーで変更番号が何度変わるかをオーナーの Windows 機で確かめる。

Windows 実機での確認 (2026-12-09、GPU 機・Windows 11 10.0.26200。結果は doc-1 §6.5 の Windows での確認と実測):
- cargo test 240 件 (double_copy の 11 件を含む)、cargo clippy --all-targets、cargo fmt --check が Windows で通った。pnpm tauri build --no-bundle も通った。
- 1 回のコピーで変更番号は、メモ帳の Ctrl+C では約 2 ms の間に 8、Set-Clipboard では 5 進んだ。どちらも 60 ms の間にまとまる。
- 最初の実装 (Tauri の set_focus) では、メモ帳での 2 回コピー 10 回のうち 2 回で、訳したのにウィンドウが前面に出なかった。tao 0.37.2 の set_focus は SetForegroundWindow を拒まれると Alt キーを合成して呼び直す。その Alt でメモ帳がメニューのキー操作の待ち受けに入り、続く Ctrl+C がコピーにならなかった。オーナー判断で TASK-41 の中で直した (計画の 7)。
- 直した後は、メモ帳での 2 回コピー 10 回すべてで、2 回目のコピーから約 30 ms で前面に出て訳した。常駐中の 2 回コピーと、exe の 2 回目の起動でも前面に出た。メモ帳がメニューの待ち受けに入ることはなくなった。
- 1 回だけのコピー、間隔の空いた 2 回、3 回のコピー、画像、アプリ内のコピー (コピーボタン、Ctrl+Shift+C、原文欄の Ctrl+C)、設定の無効化と有効化、CPU 負荷 (監視中 0.078 秒/分) は、直す前のビルドで確かめた。どれも前面に出す方法には関わらない。
- 確かめていないこと: 手で押した Ctrl+C (どれも SendInput のキー入力で確かめた)。直した後に通知領域のアイコンから開き直したとき。

PR #35 の 2 回目のレビューの [P2] (2026-12-09): AttachThreadInput でつないでいる間の切り替えは前面のアプリの応答を待つので、コピー元が応答しなくなるとメインスレッドも止まる。オーナー判断で、Windows が応答なしと判断しているアプリ (IsHungAppWindow) にはつながないようにした。確かめた直後に応答しなくなる場合は防げない。応答しているアプリでの動きは変わらないが、Windows の実機ではまだ確かめていない。

PR #35 の 3 回目のレビューでも同じ [P2] が出た (IsHungAppWindow が応答なしと判断するのは約 5 秒後なので、コピーの直後に止まったアプリには防げない)。オーナー判断 (2026-12-09) で、前面に出す処理をそのたびに起こす専用のスレッドへ移し、メインスレッドは前面のアプリの入力につながないようにした。lib.rs からは今までどおり run_on_main_thread で呼び、先に積んだ show の後にスレッドを起こす。ウィンドウを持たないスレッドから前面に出せるかは、Windows の実機で確かめる必要がある。

前面に出す処理を専用のスレッドへ移した後 (89940f7) の Windows での確認 (2026-12-09、オーナー): メモ帳での 2 回コピー 10 回中 10 回、2 回目のコピーから 15〜31 ms で前面に出て訳した。常駐中の 2 回コピーと exe の 2 回目の起動でも前面に出た。メモ帳にアクセスキーの表示やメニューの待ち受けは残らなかった。Windows での cargo test は 240 件が通った。結果は doc-1 §6.5 の Windows での確認と実測に書いた。応答しないアプリでの動きは確かめていない。
<!-- SECTION:NOTES:END -->
