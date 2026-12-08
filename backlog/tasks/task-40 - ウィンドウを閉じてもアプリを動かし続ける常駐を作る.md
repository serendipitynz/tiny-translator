---
id: TASK-40
title: ウィンドウを閉じてもアプリを動かし続ける常駐を作る
status: To Do
assignee: []
created_date: '2026-12-07T22:51:47Z'
updated_date: '2026-12-07T22:51:59Z'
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
- [ ] #1 設定で常駐を有効にすると、ウィンドウを閉じてもアプリが終了せず、ウィンドウを開き直せる
- [ ] #2 常駐中にアプリをもう一度起動したとき (macOS では Dock・Finder・Spotlight からの再オープンを含む)、ウィンドウが開いて前面に出る
- [ ] #3 常駐中もアプリを明示的に終了でき、そのとき翻訳エンジンも終了する
- [ ] #4 常駐を無効にしているときは、今と同じくウィンドウを閉じるとアプリが終了する
- [ ] #5 常駐中 (翻訳エンジンの解放後) のメモリを macOS と Windows で測り、ウィンドウを開き直す入口と合わせて doc-1 §5 に書いている
<!-- AC:END -->
