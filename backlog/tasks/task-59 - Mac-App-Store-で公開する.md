---
id: TASK-59
title: Mac App Store で公開する
status: To Do
assignee: []
created_date: '2026-12-24T05:22:40Z'
labels: []
milestone: m-6
dependencies:
  - TASK-56
  - TASK-57
references:
  - https://developer.apple.com/app-store/review/guidelines/
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: task
ordinal: 59000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-54 で Mac App Store へ進むと決めた場合だけ行う。モデルの初回ダウンロードが審査でどう判断されるかは、提出するまで確定しない。規約への同意・提出の操作はオーナーが行う。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 審査の担当者向けに、モデルのダウンロードが要ること、モデルは実行コードではないこと、翻訳が端末の中で完結することを書いた説明を提出している
- [ ] #2 審査を通って公開され、App Store から入れたアプリでモデルの入手と翻訳ができる
- [ ] #3 次のバージョンを提出し、App Store 経由で更新されて履歴・設定・モデルが残ることを確かめている
- [ ] #4 審査で指摘を受けた場合は、内容と対応を記録し、公開をやめる場合はその判断を doc-1 に記録している
- [ ] #5 README に App Store からの入手方法と直接配布版との違いを、リリースの手順に App Store への提出を書いている
<!-- AC:END -->
