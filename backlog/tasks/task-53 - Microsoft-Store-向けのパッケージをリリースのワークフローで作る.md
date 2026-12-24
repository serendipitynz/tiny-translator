---
id: TASK-53
title: Microsoft Store 向けのパッケージをリリースのワークフローで作る
status: To Do
assignee: []
created_date: '2026-12-24T05:22:39Z'
updated_date: '2026-12-24T05:22:45Z'
labels: []
milestone: m-6
dependencies:
  - TASK-51
  - TASK-52
references:
  - https://v2.tauri.app/distribute/microsoft-store/
  - .github/workflows/release.yml
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tauri は MSIX を出力しないので、手作業で作ると中身やバージョン番号の誤りに気付きにくい。直接配布版と同じタグから、同じ検査を通して作れるようにする。提出の形式は TASK-52 の決定に従い、EXE/MSI に決まった場合は受入条件の MSIX をその形式に読み替える。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 バージョンのタグから、直接配布版の配布物とは別に Store へ提出できる MSIX ができる
- [ ] #2 MSIX に llama-server.exe・CLI・THIRD-PARTY-LICENSES.txt・アイコンが入っていることをワークフローが検査する
- [ ] #3 MSIX のバージョンがアプリのバージョンと対応し、対応の決まりを doc-1 に書いている
- [ ] #4 できた MSIX が Windows App Certification Kit の検査を通るか、通らない項目と理由を記録している
- [ ] #5 TASK-52 で見つかった動作の違いを直しているか、直さない理由を doc-1 に書いている
- [ ] #6 直接配布版の配布物と latest.json は今までと同じに作られる
<!-- AC:END -->
