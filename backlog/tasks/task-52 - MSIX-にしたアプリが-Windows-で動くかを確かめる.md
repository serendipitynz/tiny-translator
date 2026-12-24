---
id: TASK-52
title: MSIX にしたアプリが Windows で動くかを確かめる
status: To Do
assignee: []
created_date: '2026-12-24T05:22:39Z'
labels: []
milestone: m-6
dependencies: []
references:
  - https://v2.tauri.app/distribute/microsoft-store/
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: spike
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Microsoft Store へは MSIX と EXE/MSI のどちらでも出せる。EXE/MSI はコード署名証明書と WebView2 を含むオフラインインストーラー (約 127 MB 増) が要るが、MSIX は Store が署名するので証明書を買わずに済む。そのため MSIX を第一候補にする (2026-12-24 の調査)。ただし Tauri は MSIX を出力せず、MSIX では AppData への書き込みがパッケージごとの場所へ移されることがあるため、翻訳エンジン・モデル・CLI が今のまま動くかは試さないと分からない。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 手元で作って入れた MSIX のアプリで、モデルの入手・翻訳・履歴の保存・終了時の llama-server.exe の終了ができるかを記録している
- [ ] #2 モデル・履歴・設定の実際の保存先、直接配布版のデータが見えるか、アンインストールで消えるものを記録している
- [ ] #3 同梱の CLI をターミナルから呼べるか、アプリと同じモデルと設定を使えるかを記録している
- [ ] #4 常駐・2 回コピー・二重起動の防止が直接配布版と同じに動くかを記録している
- [ ] #5 MSIX と EXE/MSI のどちらで出すかをオーナーが決め、理由とともに doc-1 に書いている
<!-- AC:END -->
