---
id: TASK-48
title: 設定画面の説明文を、動いている OS の内容だけにする
status: To Do
assignee: []
created_date: '2026-12-20T01:54:03Z'
updated_date: '2026-12-20T04:03:57Z'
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
- [ ] #1 macOS では、設定画面の説明文に Windows の操作 (Ctrl+C・通知領域など) が出ない
- [ ] #2 Windows では、設定画面の説明文に macOS の操作 (Cmd+C・Cmd+Q・Dock など) が出ない
- [ ] #3 「2 回コピーで翻訳する」と「ウィンドウを閉じても常駐する」の説明文が、それぞれの OS で文として自然に読める
- [ ] #4 OS ごとに出し分けた説明文をテストで確かめている
- [ ] #5 macOS と Windows の両方で設定画面を開いて確かめている
<!-- AC:END -->
