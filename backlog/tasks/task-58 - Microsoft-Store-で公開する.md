---
id: TASK-58
title: Microsoft Store で公開する
status: To Do
assignee: []
created_date: '2026-12-24T05:22:40Z'
labels: []
milestone: m-6
dependencies:
  - TASK-53
  - TASK-57
references:
  - https://v2.tauri.app/distribute/microsoft-store/
  - >-
    https://learn.microsoft.com/windows/apps/publish/partner-center/opening-a-developer-account
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: task
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
未署名のインストーラーはブラウザーのダウンロードで警告が出る (TASK-26)。Store から入れられるようにすると、この警告なしで導入と更新ができる。開発者アカウントの作成・規約への同意・提出の操作はオーナーが行う。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 オーナーが開発者アカウントを用意し、アプリの名前を予約している
- [ ] #2 審査を通って公開され、Store から入れたアプリでモデルの入手と翻訳ができる
- [ ] #3 次のバージョンを提出し、Store 経由で更新されて履歴・設定・モデルが残ることを確かめている
- [ ] #4 審査で指摘を受けた場合は、内容と対応を記録している
- [ ] #5 README に Store からの入手方法を、リリースの手順に Store への提出を書いている
<!-- AC:END -->
