---
id: TASK-48
title: 設定画面の説明文を、動いている OS の内容だけにする
status: In Review
assignee: []
created_date: '2026-12-20T01:54:03Z'
updated_date: '2026-12-21T09:16:57Z'
labels: []
dependencies: []
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
設定画面の「起動と終了」の説明文は、macOS と Windows の両方の操作を 1 つの文に並べている (「2 回コピーで翻訳する」の「macOS では Cmd+C を、Windows では Ctrl+C を」、常駐の「macOS では Dock のアイコンから、Windows では通知領域のアイコンから」と終了の方法)。利用者が使っているのはどちらか一方なので、もう一方の説明は読む手間を増やすだけである。オーナーの要望 (2026-12-20) で、macOS では macOS の内容だけ、Windows では Windows の内容だけを出す。OS は既に platform コマンドで画面に渡している (TASK-44 で macOS だけ Dock の設定を出すために使った)。Cmd+Q をウィンドウを閉じる操作にし、アプリの終了を Option+Cmd+Q に変えるタスク (TASK-46) が先に入れば、常駐の説明文の終了の方法はそちらの内容に合わせる。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 macOS では、設定画面の説明文に Windows の操作 (Ctrl+C・通知領域など) が出ない
- [x] #2 Windows では、設定画面の説明文に macOS の操作 (Cmd+C・Cmd+Q・Dock など) が出ない
- [x] #3 「2 回コピーで翻訳する」と「ウィンドウを閉じても常駐する」の説明文が、それぞれの OS で文として自然に読める
- [x] #4 OS ごとに出し分けた説明文をテストで確かめている
- [x] #5 macOS と Windows の両方で設定画面を開いて確かめている
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 「2 回コピーで翻訳する」と「ウィンドウを閉じても常駐する」の説明文を、macOS か否かを受けて返す純粋関数 (src/lib/startup-descriptions.ts) に移す。常駐の終了の方法は TASK-46 の Option+Cmd+Q に合わせる
2. SettingsWindow.svelte はその関数で説明文を出す。OS の読み取り (platform) を設定の読み込みが待ってから画面を出し、macOS で Windows の文が一瞬出ることを防ぐ
3. vitest で OS ごとの文に相手の OS の操作が出ないことを確かめる
4. macOS でビルドして設定画面の文を読む。Windows はオーナーの手元で確かめてもらう
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2 つの説明文を `src/lib/startup-descriptions.ts` の `startupDescriptions(macos)` に移し、設定ウィンドウはその戻り値を出す。文を Svelte のテンプレートに `{#if macos}` で 2 組並べる形にしなかったのは、OS ごとの文をそのまま vitest で確かめるため (AC #4)。macOS 以外は Windows の文を出す (アプリを配るのは macOS と Windows だけ)。
- 常駐の説明文の終了の方法は、TASK-46 で入った Option+Cmd+Q と Dock のメニューの「終了」に合わせた。
- 設定の読み込み (`load`) は `platform` の結果も待ってから画面を描く。待たないと、設定の読み込みが先に終わったときに macOS でも Windows の文 (既定の `macos = false`) が一瞬出る。`platform` が失敗したときは今までどおり `macos = false` のまま進む。
- doc-1 §8.5 に「説明文を動いている OS の内容だけにする (TASK-48)」を足した。

確かめたこと:
- `pnpm test` (18 ファイル 130 件)、`pnpm check` (0 errors / 0 warnings)、`pnpm lint` が通った。新しい `startup-descriptions.test.ts` は、macOS の文に Windows・Ctrl・通知領域が無く、Windows の文に macOS・Cmd・Option・Dock が無く、それぞれ Cmd+C / Ctrl+C と開き直し・終了の方法を含むことを確かめる。
- MacBook Air (M2)、macOS 26.7.3 で `pnpm tauri build --bundles app` のアプリを開き、メニューの「Settings…」で設定ウィンドウを開いて、ウィンドウ内の全テキスト (116 要素) をアクセシビリティで読んだ。「2 回コピーで翻訳する」は Cmd+C の文、「ウィンドウを閉じても常駐する」は Dock と Option+Cmd+Q の文で、Ctrl・通知領域・Windows はどこにも出なかった (AC #1)。

まだ確かめていないこと: Windows 機での設定画面 (AC #2・#5)。Windows の文はテストでのみ確かめている。

Windows: 利用者が Windows 機で設定ウィンドウを開き、「2 回コピーで翻訳する」が Ctrl+C の文、「ウィンドウを閉じても常駐する」が通知領域のアイコンから開き直して終了する文で、Cmd・Option・Dock・macOS が出ないことを確かめた (2026-12-21、スクリーンショットで確認。AC #2・#5)。
<!-- SECTION:NOTES:END -->
