---
id: TASK-57
title: ストアの掲載情報とプライバシーポリシーを用意する
status: To Do
assignee: []
created_date: '2026-12-24T05:22:40Z'
labels: []
milestone: m-6
dependencies: []
references:
  - https://developer.apple.com/app-store/review/guidelines/
  - https://plamo.preferredai.jp/info/plamo-community-license-ja
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: task
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
どちらのストアも、説明文・スクリーンショット・プライバシーポリシーなどの掲載情報が要る。原文と訳文を端末の外へ送らないことはこのアプリの利点だが、モデルの入手では Hugging Face へ接続するので、正確に書き分ける必要がある。また PLaMo Community License は商業目的の利用に事前の登録を求めており (doc-1 §10.1・§10.2)、ストアでの配布がそれに当たるかは価格によって変わりうる。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 価格 (無料か有料か) と、PLaMo Community License の商用利用の登録が要るかをオーナーが決め、doc-1 に記録している
- [ ] #2 プライバシーポリシーを日本語と英語で公開し、端末に保存するもの、通信する相手と目的を実装と合う形で書いている
- [ ] #3 説明文を日本語と英語で用意し、Built with PLaMo の表示、初回にモデルのダウンロードが要ることとその大きさ、必要なメモリを書いている
- [ ] #4 Windows と macOS のスクリーンショットを、各ストアが求める大きさで日本語と英語の画面について用意している
- [ ] #5 問い合わせ先の URL を用意している
<!-- AC:END -->
