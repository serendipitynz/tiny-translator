---
id: TASK-47
title: 設定画面をメイン画面のモーダルから別ウィンドウにする
status: In Review
assignee: []
created_date: '2026-12-20T01:53:55Z'
updated_date: '2026-12-21T03:03:56Z'
labels: []
dependencies: []
references:
  - backlog/tasks/task-21 - 設定画面を作る.md
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
設定画面は今、メイン画面に重ねる作業のモーダル (doc-1 §8.5、snz-design doc-9 §6.6) で、開いている間はメイン画面が隠れて操作できない。オーナーの要望 (2026-12-20) で、設定画面を別ウィンドウで開くようにする。別ウィンドウにすると、下書きを編集して [保存] で確定する形・保存していない変更の破棄前確認・保存後の通知 (doc-1 §8.5) を新しいウィンドウでどう保つか、保存した設定 (配色は localStorage、ほかは settings.json) をメイン画面へどう反映するか、設定ウィンドウの位置と大きさを保存するか、メイン画面を閉じたとき (常駐の有無、Dock にアイコンを出さない常駐 TASK-44) に設定ウィンドウをどうするか、設定画面から開くライセンスの表示 (TASK-29) をどこに出すかを決める必要がある。これらは着手時に決める。Cmd+, で設定を開くタスクが先に入っていれば、そのショートカットもこの別ウィンドウを開くようにする。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 設定ボタン (と Cmd+, / Ctrl+, が入っていればそのショートカット) で、設定画面がメイン画面とは別のウィンドウで開く
- [x] #2 設定ウィンドウが開いているときにもう一度開こうとすると、2 つ目は開かず既存の設定ウィンドウが前面に出る
- [x] #3 設定ウィンドウを開いている間もメイン画面で翻訳できる
- [x] #4 保存した設定 (配色・翻訳の向き・モデルなど) が、アプリを開き直さずにメイン画面と翻訳エンジンへ反映される
- [x] #5 保存していない変更があるまま設定ウィンドウを閉じると、今のモーダルと同じく破棄前確認が出る
- [x] #6 メイン画面を閉じたときの設定ウィンドウの扱い (常駐の有効・無効それぞれ) を決め、そのとおりに動く
- [x] #7 macOS と Windows の両方で確かめている
- [x] #8 doc-1 §8.5 を別ウィンドウの形に改めている
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
着手時に決めたこと (2026-12-21 オーナー判断。4 つとも提示した推奨案):
- メイン画面を閉じたとき: 常駐が有効なら設定ウィンドウもメイン画面と一緒に隠し、開き直したときに下書きを残したまま両方を出す。常駐が無効ならアプリごと終了し、下書きは確認なしで破棄する (今のモーダルと同じ結果)
- 設定ウィンドウの位置と大きさは tauri-plugin-window-state で保存する (メイン画面と同じ)
- [保存] に成功したら設定ウィンドウを閉じ、メイン画面に「設定を保存しました」の一時的な通知を出す
- ライセンスの表示とモデルの入手は、設定ウィンドウの中のモーダルのまま

1. Rust: ラベル settings のウィンドウを開くコマンド settings_open を作る。あれば出して前面に、なければ隠した状態で作り (window-state が位置を戻してから) 出す。Windows では作るときに WebView2 のブラウザ用のキーも止める
2. Rust: メイン画面を常駐で隠すときは設定ウィンドウも隠し、bring_up でメイン画面より先に出し直す。メイン画面が破棄されたら設定ウィンドウも破棄する。2 回コピーの app_in_front は設定ウィンドウのフォーカスも数える
3. Rust: settings_save と cmd_q_notice_off の後に settings-changed を全ウィンドウへ送る。設定ウィンドウが破棄されたら settings-closed をメイン画面へ送る
4. 画面: main.ts はウィンドウのラベルで App と SettingsWindow を切り替える (index.html の配色スクリプトを共有するため)。SettingsModal を SettingsWindow にし、Modal の代わりにウィンドウ全体の配置にする。閉じる要求 (閉じるボタン・Cmd+W・Cmd+Q・Escape・キャンセル) は onCloseRequested と同じ破棄前確認を通す
5. メイン画面: 設定ボタン・Ctrl+,・メニューの Settings… は settings_open を呼ぶ。settings-changed で設定を、appearance-changed で配色を、settings-saved で通知を、settings-closed でモデルの有無を受ける
6. capability に settings ウィンドウと core:window:allow-destroy を足す
7. テスト・lint・型チェック、macOS で確認、doc-1 §8.5 (と §5.1・§8.1・§8.2 の関係する箇所) を改める。Windows の確認はオーナーに依頼する
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
着手時の 4 つの判断 (2026-12-21 オーナー) は計画の冒頭と doc-1 §8.5「別ウィンドウ (TASK-47)」に書いた。

- ウィンドウの作り: 設定ウィンドウ用に別の HTML を作らず、index.html を共有して main.ts がウィンドウのラベルで画面を選ぶ形にした。別の HTML にすると、最初の描画より前に配色を決める head のスクリプト (§8.3) を 2 か所に持つことになるため。
- 反映の経路: 保存した設定は Rust の settings-changed で全ウィンドウに送る。配色だけは画面どうしのイベント (appearance-changed) で送る。localStorage の storage イベントは保存に失敗した配色では起きないため使わなかった。
- メニューの Settings… は今までどおりメイン画面へ open-settings を送り、メイン画面が settings_open を呼ぶ。こうすると、Cmd+Q の注意が出ている間は開かない (TASK-45) という判断がそのまま残る。
- 2 回コピーの「アプリが前面にある」状態に、設定ウィンドウのフォーカスも含めた。含めないと、設定ウィンドウで翻訳しないキーを 2 回コピーしたときにメイン画面で翻訳が始まる。
- モデルの入手中は設定ウィンドウを閉じない。入手のモーダルの × と同じ扱いで、閉じると入手を止める手段が画面から消えるため。

確認 (macOS 26.7.3、MacBook Air M2、pnpm tauri build --bundles app、2B): 結果は doc-1 §8.5 に書いた。AC #2〜#6 はそこにある操作の結果で確かめた。設定ウィンドウを開いたままの翻訳、中国語 (簡体字) への翻訳先の変更、OS が Light のまま Dark で描かれたこと、閉じ方 5 通りすべてでの破棄前確認、常駐の有効・無効それぞれでメイン画面を閉じたときの動き、である。
pnpm check・pnpm lint・pnpm test (124 件)・cargo fmt --check・cargo clippy --all-targets・cargo test (270 件) は通った。
Windows 向けの cargo clippy はこの Mac で ring の C のビルドが通らず、実行できていない (Windows だけのコード: settings_window::open の中の disable_browser_keys の呼び出しと、その引数を WebviewWindow に変えた部分)。

まだチェックしていない AC:
- #1: macOS の設定ボタンと Cmd+, は確かめた。Windows の Ctrl+, はまだ (TASK-45 と同じく、Windows で確かめてからチェックする)。
- #7: Windows での確認はまだ。Windows 機で pnpm tauri dev を起動し、上の macOS と同じ項目を確かめる必要がある。特に、Ctrl+, と設定ボタンで設定ウィンドウが開くか、通知領域のアイコンを使う常駐で設定ウィンドウが隠れて戻るか、WebView2 のブラウザ用のキー (F5 など) が設定ウィンドウでも止まっているか。

確かめていないこと: 手で押したキー、モデルの入手中に閉じようとしたとき。確認のあとで、アプリデータの settings.json と .window-state.json はバックアップから元に戻した。配色は設定画面から標準・OS 追従に戻して保存したので、localStorage には初期値と同じ値が明示的に書かれている。

PR#42 のレビュー (Codex、1 回目) の [P2] で直したこと: モデルの入手が成功すると、入手のモーダルは running を null にしたその場で外されるため、$effect で親へ渡していた「入手中」が true のまま残り、設定ウィンドウが閉じられなくなっていた。入手の開始と終了のときに onrunning を同期で呼ぶ形に改めた。回帰テストは足していない。vitest は node 環境でコンポーネントを描画できず、jsdom などの依存を足す必要があるため。実際にモデルを入手する経路での確認もしていない。

Windows の確認 (2026-12-21): 利用者が Windows 機で pnpm tauri dev を起動して手で操作し、Ctrl+, と設定ボタンで開くこと、2 つ目は開かず既存のウィンドウが前面に出ること、開いたまま翻訳できること、保存した内容が反映されること、破棄前確認、常駐の有効・無効それぞれでメイン画面を閉じたときの動き、F5・Ctrl+R が止まっていること、位置と大きさの保存を確かめた。結果は doc-1 §8.5 に書いた。これで AC #1 と #7 を満たした。
<!-- SECTION:NOTES:END -->
