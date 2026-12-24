---
id: TASK-55
title: macOS のストア版をサンドボックスの中で動くようにする
status: To Do
assignee: []
created_date: '2026-12-24T05:22:39Z'
labels: []
milestone: m-6
dependencies:
  - TASK-51
  - TASK-54
references:
  - >-
    https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html
  - src-tauri/src/engine.rs
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-54 で Mac App Store へ進むと決めた場合だけ行う。サンドボックスで動かない処理を、ストア版でも動く形にする。データの置き場所がアプリのコンテナへ移るので、直接配布版から乗り換えた利用者の履歴・設定・モデル (最大 5.3 GB) の扱いも決める必要がある。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 ストア版で、モデルの入手・翻訳・停止・履歴・設定・自動解放・メモリの表示が使える
- [ ] #2 アプリの終了後に llama-server が残らず、強制終了で残ったものは次の起動で終了する
- [ ] #3 直接配布版のデータを引き継ぐかどうかと、両方の版を同じ Mac に入れたときの動作を決め、doc-1 に書いている
- [ ] #4 ストア版での CLI の扱いを決め、直接配布版と違う点を README に書いている
- [ ] #5 ストア版の entitlement は使う機能に必要なものだけで、理由を doc-1 に書いている
- [ ] #6 直接配布版の動作は変わらず、cargo test・clippy と pnpm check・lint・test が通る
<!-- AC:END -->
