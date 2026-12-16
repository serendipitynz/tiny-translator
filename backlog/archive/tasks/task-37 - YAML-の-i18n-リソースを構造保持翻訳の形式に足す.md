---
id: TASK-37
title: YAML の i18n リソースを構造保持翻訳の形式に足す
status: To Do
assignee: []
created_date: '2026-11-11T02:30:00Z'
updated_date: '2026-12-16T21:29:41Z'
labels: []
dependencies:
  - TASK-31
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-31 で ARB と Apple .strings を足したとき、YAML (Rails の config/locales、i18next や vue-i18n の YAML など) は別タスクに分けた (2026-11-11 オーナー判断)。キー・コメント・字下げ・引用符の種類を変えずに値だけを差し替えるには、原文の位置を持つ YAML パーサーが要り、依存を足すことになる見込みが高い。ブロックスカラー (| と >)・フロースタイル・アンカーとエイリアス・複数文書の扱いも決める必要がある。依存を足すならオーナーの承認が要る。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 doc-1 §7.1 に YAML の訳す部分と訳さない部分を書いている
- [ ] #2 キー・コメント・字下げ・引用符の種類を変えずに、訳すべき文字列の値だけを訳したファイルを出力できる
- [ ] #3 TASK-28 で守ると決めたプレースホルダーが原文のとおりに残る
- [ ] #4 形式の自動判定 (doc-1 §7.2) で判定され、形式の選択欄からも選べる
- [ ] #5 訳したファイルを YAML パーサーで読み戻せることをテストで確かめている
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-17 オーナー判断で着手せずにアーカイブした。i18n のリソースファイルを訳すのはアプリ開発の補助としての使い方で、オーナーにはその利用の想定があまりない。この用途には既存のツール (Lingo.dev CLI、i18n-ai-translate、lokit、XCBabel、Weblate など。いくつかは Ollama のローカル LLM で動く) があり、差分翻訳や CI への組み込みまで持つものもある。必要になったら backlog task restore で戻す。
<!-- SECTION:NOTES:END -->
