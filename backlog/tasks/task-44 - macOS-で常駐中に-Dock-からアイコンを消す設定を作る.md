---
id: TASK-44
title: macOS で常駐中に Dock からアイコンを消す設定を作る
status: Done
assignee: []
created_date: '2026-12-09T01:59:58Z'
updated_date: '2026-12-09T03:43:26Z'
labels: []
dependencies: []
references:
  - backlog/tasks/task-40 - ウィンドウを閉じてもアプリを動かし続ける常駐を作る.md
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
macOS で常駐 (TASK-40) を有効にしてウィンドウを閉じると、アプリは Dock にアイコンを残したまま動き続ける。利用者は、常駐中は Dock にもメニューバーにも何も出さず、隠れて動き続けてほしいと望んでいる (2026-12-09 オーナー要望)。ウィンドウを出している間は、今までどおり Dock にアイコンを出す。TASK-40 では開き直す入口を Dock にし、メニューバーのアイコンは置かないと決めていた (doc-1 §5.1)。この設定を有効にすると Dock という入口がなくなるので、開き直す入口は Finder・Spotlight からの再オープン (doc-1 §5) と 2 回コピー (doc-1 §6.5) になる。常駐用にクリップボードを監視するだけの小さなアプリを同梱する案もオーナーから出たが、それは常駐中のメモリ (約 85 MB) をさらに減らしたいときの別の案とした。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 設定画面の「起動と終了」に、macOS でだけ「常駐中は Dock にアイコンを出さない」の設定があり、既定は無効である
- [x] #2 設定を有効にして常駐中にウィンドウを閉じると、Dock からアプリのアイコンが消え、直前に使っていたアプリが前面に戻る
- [x] #3 Finder・Spotlight から開き直すか 2 回コピーで翻訳すると、Dock にアイコンが戻り、ウィンドウとメニューバーが出て前面に来る
- [x] #4 Dock にアイコンがない常駐中も、アプリを開き直してから Cmd+Q で終了でき、そのとき翻訳エンジンも終了する
- [x] #5 設定が無効のときと Windows では、今までと動作が変わらない
- [x] #6 doc-1 §5.1 に、この設定と開き直す入口・終了の方法を書いている
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. settings.json に hideDockIcon (既定 false) を足す (Rust と画面の型・テスト)
2. background.rs: 常駐で隠すとき、macOS で hideDockIcon が有効なら活性化ポリシーを Accessory にし、アプリを隠して直前のアプリを前面に戻す
3. lib.rs の bring_up: ウィンドウを出す前に活性化ポリシーを Regular に戻す (再オープン・2 回目の起動・2 回コピーの共通経路)
4. 画面: OS を返すコマンドを足し、macOS で常駐が有効なときだけ設定のチェックボックスを出す
5. .app をビルドし、lsappinfo で Dock の有無と前面のアプリを確かめる
6. doc-1 §5.1 に書く
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
設定は settings.json の hideDockIcon (既定 false)。閉じるときに活性化ポリシーを Accessory にしてアプリを隠し (直前のアプリを前面に戻すため)、bring_up でウィンドウを出す前に Regular に戻して非表示を解く。tao の set_dock_visibility は、アイコンを戻してから 1 秒以内の非表示を無視するので使わない。画面は platform コマンドで OS を受け取り、macOS で常駐が有効なときだけチェックボックスを出す。

- 確認 (macOS 26.7.3、M2 24 GB、pnpm tauri build --bundles app の .app、2B): 閉じると UIElement になり、直前のアプリが前面に戻り、llama-server が終了した。open での再オープンと 2 回コピー (pbcopy を 0.2 秒間隔で 2 回) で Foreground に戻り、ウィンドウとメニューバーが前面に出て、llama-server が起動した。開いて 0.3 秒後に閉じても UIElement になった。開き直してからの Cmd+Q でアプリと llama-server が両方終了した。hideDockIcon が無効なら閉じても Foreground のまま。詳細は doc-1 §5.1。
- 確認を始めたころ、2 回コピーに反応しない回が数回あった。判定の時刻をログに出してからの 27 回では再現せず、原因は不明 (doc-1 §5.1 に記録)。手で押した Cmd+C、Spotlight と Finder の手操作、設定画面の見た目は未確認。
- テスト: cargo test 270 件 (1 件 ignored)、cargo clippy --all-targets、cargo fmt --check、vitest 114 件、svelte-check、biome がすべて通った。

- 設定画面の確認 (マージ後、ビルドした .app。アクセシビリティ API でチェックボックスの一覧と状態を読み、画面を撮って確かめた): 常駐が有効なとき、「ウィンドウを閉じても常駐する」の直後に「常駐中は Dock にアイコンを出さない」が未チェックで出て、説明文も表示された。常駐のチェックを外すと消えた。保存せずに終了し、settings.json が変わっていないことを確かめた (AC #1)。
- Windows (AC #5): 実機では動かしていない。Dock を出し入れする処理は cfg(target_os = "macos") の中だけにあって Windows では何もせず、画面のチェックボックスも platform が macos のときだけ出すので、Windows の動作は変わらないと判断した。

- Windows (AC #5) の実機での確認 (2026-12-09): オーナーが Windows で動かし、問題がないことを確かめた。上の「Windows の実機では動かしていない」はこれで解消した。
<!-- SECTION:NOTES:END -->
