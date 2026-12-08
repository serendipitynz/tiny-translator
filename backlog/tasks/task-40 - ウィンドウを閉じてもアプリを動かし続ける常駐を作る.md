---
id: TASK-40
title: ウィンドウを閉じてもアプリを動かし続ける常駐を作る
status: Done
assignee: []
created_date: '2026-12-07T22:51:47Z'
updated_date: '2026-12-08T08:33:03Z'
labels: []
dependencies: []
references:
  - https://github.com/tanakh/plamo-translate-desktop
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
2 回コピーで翻訳を始める機能 (TASK-41) はクリップボードを監視し続ける必要があるが、今はウィンドウを閉じるとアプリが終了する (Tauri の既定の動作で、`RunEvent::ExitRequested` を止めていない)。常駐中のメモリは、翻訳エンジンの自動解放の後で約 77 MB (アクティビティモニタの「メモリ」で、本体と WebKit の 3 プロセスの合計。doc-1 §4.5「アプリ全体のメモリ」、2026-12-08 計測)。常駐を既定で有効にするか、ウィンドウを閉じたときに翻訳エンジンをすぐ解放するか、WebView も破棄してさらに減らすか、ウィンドウを開き直す入口 (macOS の Dock かメニューバー、Windows の通知領域) をどうするかは着手時に決める。参考として、tanakh/plamo-translate-desktop 0.6.0 は「ウィンドウを閉じても常駐する」設定 (既定はオフ) を持ち、閉じている間はモデルをメモリから外す (doc-2 §1.1)。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 設定で常駐を有効にすると、ウィンドウを閉じてもアプリが終了せず、ウィンドウを開き直せる
- [x] #2 常駐中にアプリをもう一度起動したとき (macOS では Dock・Finder・Spotlight からの再オープンを含む)、ウィンドウが開いて前面に出る
- [x] #3 常駐中もアプリを明示的に終了でき、そのとき翻訳エンジンも終了する
- [x] #4 常駐を無効にしているときは、今と同じくウィンドウを閉じるとアプリが終了する
- [x] #5 常駐中 (翻訳エンジンの解放後) のメモリを macOS と Windows で測り、ウィンドウを開き直す入口と合わせて doc-1 §5 に書いている
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
着手時の判断 (2026-12-08 オーナー判断): 常駐は既定で無効。常駐中にウィンドウを閉じたら翻訳エンジンをすぐ解放する。ウィンドウ (WebView) は破棄せず隠す。開き直す入口は macOS が Dock (既存の再オープン)、Windows が通知領域のアイコン (tauri の tray-icon feature を Windows だけで有効にする。新しい依存 tray-icon クレートの追加を承認済み)。
1. settings.json に runInBackground (既定 false) を足す (Rust と画面の型・テスト)
2. Engine に release() を足す: すぐ停止中にする。翻訳中なら、その翻訳が終わったときに停止する
3. lib.rs: メインウィンドウの CloseRequested で、常駐が有効なら閉じずに隠し、翻訳を止めてエンジンを解放する。launched_again は隠れていたウィンドウを出すときにエンジンを先に起動する
4. Windows: 常駐が有効な間だけ通知領域にアイコンを置く (クリックで開く、メニューに「開く」「終了」)。設定の保存で出し入れする
5. 設定画面の「起動時」を「起動と終了」にし、常駐のチェックボックスを置く
6. macOS で常駐中 (隠した状態・エンジン解放後) のメモリを測り、入口と合わせて doc-1 §5 (と §4.5・§8.5) に書く。Windows の計測はオーナーの実機で行う
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
着手時の判断 (2026-12-08 オーナー判断) は Implementation Plan の冒頭のとおり。設定は settings.json の runInBackground (既定 false)。

- 閉じるときは、翻訳中の翻訳を止めてから Engine::release() を呼ぶ。待機中・読み込み中のエンジンはその場で止め、翻訳がまだエンジンを掴んでいれば、その翻訳がエンジンを手放した時点で止める。それまでに start() が来たら止めない。自動解放までの時間を待たずに止めるのは、閉じたことを「当分翻訳しない」合図と読んだため。
- 開き直すとき (Dock の再オープン、2 回目の起動、Windows の通知領域) は、隠れていたウィンドウを出す前にエンジンを起動する。
- Windows で通知領域のアイコンを置けなかったときは、閉じると常駐せず終了する。開き直す手段も終了する手段もないアプリを残さないため。tray-icon feature は Windows の target 依存にだけ付け、macOS のビルドには入れていない。
- 確認 (macOS 26.7.3、M2 24 GB、pnpm tauri build --bundles app の .app、2B): 閉じると同じプロセスが残ってウィンドウが消え llama-server が終了 (AC #1)。open で開き直すと同じプロセスのままウィンドウが前面に出て llama-server が起動 (AC #1・#2。Dock のアイコンと同じ再オープン)。隠した状態で終了の Apple イベント (Dock の「終了」と同じ) を送ると終了し、エンジンが動いている状態の Cmd+Q ではアプリと llama-server が両方終了 (AC #3)。常駐を無効にして閉じると両方終了 (AC #4)。
- 常駐中のメモリ (macOS): アクティビティモニタの「メモリ」約 85 MB (本体 26・WebContent 39・GPU 14・Networking 6)、RSS 約 113〜124 MB。2B を読み込んで開いている状態は約 340 MB。doc-1 §5.1 に書いた。
- AC #5 は未チェック: Windows の実機がなく、動作もメモリも確かめていない。通知領域のコードは tauri だけに依存する小さなクレートへ写して x86_64-pc-windows-msvc 向けの cargo clippy を通しただけ (アプリ全体は ring と SQLite の C ビルドに Windows のヘッダーが要るので macOS から確かめられない)。doc-1 §11 に残した。
- テスト: cargo test 257 件 (1 件 ignored)、cargo clippy --all-targets、vitest 114 件、svelte-check、biome がすべて通った。

- Windows での確認 (2026-12-08、GPU 機: Ryzen 7 5800X・RTX 5060 Ti・48 GB、Windows 11 10.0.26200、pnpm tauri build --no-bundle の exe、2B): 常駐を無効にして閉じるとアプリと llama-server が両方終了 (AC #4)。設定画面で常駐を有効・無効にして保存すると、通知領域のアイコンが置かれ・取り除かれた。有効にして閉じるボタンで閉じると同じプロセスが残ってウィンドウが隠れ llama-server が終了 (AC #1)。常駐中に exe をもう一度起動すると同じプロセスのままウィンドウが前面に出て llama-server が起動 (AC #2)。通知領域のアイコンの左クリックとメニューの「開く」でも開き直せ、読み込み中に閉じても llama-server は終了した。読み込み中にメニューの「終了」でアプリと llama-server が両方終了 (AC #3)。通知領域の操作はオーナーが行い、プロセスとウィンドウの状態を 1 秒ごとに記録して確かめた。
- 常駐中のメモリ (Windows): アプリとその子孫のプロセスのプライベートワーキングセット (タスクマネージャーの「メモリ」) の合計が約 85〜89 MB (本体 4・WebView2 81〜85)、ワーキングセットの合計が約 377〜381 MB。2B を読み込んだ状態は約 472〜477 MB (うち llama-server 385)。doc-1 §5.1 に書き、§11 の項目を確認済みにした。上の「AC #5 は未チェック」はこれで解消した。

- レビュー (PR #34、Codex) の P2 を 43aad6e で直した: エンジンの読み込み中に始めた翻訳が待っている間に常駐で閉じると、解放で止めたエンジンを、待っていた acquire() が起動し直していた。Engine::release() が release_id を進め、その間に待っていた acquire() は AcquireError::Released で終わり、翻訳は「停止」として扱う。解放の後に始まった acquire() (開き直した後の翻訳) は今までどおりエンジンを起動する。回帰テストを 2 件追加し、cargo test は 259 件 (1 件 ignored) が通った (上のテストの行の 257 件は修正前の数)。
<!-- SECTION:NOTES:END -->
