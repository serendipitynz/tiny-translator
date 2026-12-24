---
id: TASK-56
title: Mac App Store へ提出する .pkg を作れるようにする
status: To Do
assignee: []
created_date: '2026-12-24T05:22:39Z'
labels: []
milestone: m-6
dependencies:
  - TASK-55
references:
  - https://v2.tauri.app/distribute/app-store/
  - scripts/macos-sign-build.sh
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-54 で Mac App Store へ進むと決めた場合だけ行う。今の署名は Developer ID と公証で、Mac App Store には別の証明書・プロビジョニングプロファイル・署名した .pkg が要る。直接配布版の .dmg の作り方は残したまま、提出用の作り方を足す。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 決めたコマンドかワークフローで、ストア版の署名した .pkg を作れる
- [ ] #2 .pkg の中の本体と llama-server に、それぞれ決めた entitlement と Mac App Store 用の署名が付いていることを検査する
- [ ] #3 .pkg を App Store Connect へアップロードして検証を通り、TestFlight で入れたアプリで翻訳できる
- [ ] #4 必要な証明書・プロファイル・シークレットの用意の仕方を README に書き、秘密の値はリポジトリに入れていない
- [ ] #5 直接配布版の .dmg は今までと同じに署名・公証される
<!-- AC:END -->
