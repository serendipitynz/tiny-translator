---
id: TASK-51
title: ストア版のビルドから自動更新を外せるようにする
status: To Do
assignee: []
created_date: '2026-12-24T05:22:39Z'
labels: []
milestone: m-6
dependencies: []
references:
  - https://developer.apple.com/app-store/review/guidelines/
  - src-tauri/src/update.rs
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ストアで配布するアプリはストアが更新する。Mac App Store はストア以外の更新手段を禁じており (App Review Guidelines 2.4.5 (vii))、Microsoft Store の MSIX も、アプリが自分で NSIS インストーラーを取得して入れ替えると、ストア版と直接配布版が二重に入る。今のアプリは自動更新 (doc-1 §14) を常に持つので、直接配布版とストア版を同じソースから作り分ける手段が要る。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 ストア版のビルドは、起動時にも設定画面からも新しいバージョンを確かめず、更新の通知と設定の「更新」の区画を出さない
- [ ] #2 ストア版のビルドに、更新物を取得して入れ替える処理が含まれない
- [ ] #3 直接配布版の自動更新は今までと同じに動く
- [ ] #4 macOS と Windows のそれぞれでストア版を作るコマンドを README に、作り分けの方法と理由を doc-1 に書いている
<!-- AC:END -->
