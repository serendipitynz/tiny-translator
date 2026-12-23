---
id: TASK-32
title: 変わった部分だけを訳し直す差分翻訳を作る
status: To Do
assignee: []
created_date: '2026-11-10T09:59:00Z'
updated_date: '2026-12-23T23:04:13Z'
labels: []
dependencies: []
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
リソースファイルやドキュメントは原文が少しずつ更新される。毎回全体を訳し直すと、手で直した訳が消え、変わっていない文の訳語もぶれる。前回の原文・前回の訳文・新しい原文から、増えた部分と変わった部分だけを訳し、それ以外は前回の訳文を残す (2026-11-10 オーナー判断、doc-2 §2 の差別化)。i18n のリソースファイルではキー単位、Markdown では段落などの翻訳単位で比べる形が考えられる。ファイルを入出力にする用途なので、入口は CLI (TASK-34) が自然だが、画面から使うかどうかは着手時に決める。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 前回の原文・前回の訳文・新しい原文を受け取り、増えた部分と変わった部分だけを訳した新しい訳文を出力できる
- [ ] #2 変わっていない部分は、手で直したものも含めて前回の訳文のまま残る
- [ ] #3 原文から消えた部分は、新しい訳文からも消える
- [ ] #4 比べる単位と、前回の訳文の構造が原文と合わないときの扱いを決め、doc-1 §7 に書いている
- [ ] #5 少なくとも JSON と Markdown で、上の動作をテストで確かめている
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 オーナー判断で着手せずにアーカイブした。用途の半分は i18n のリソースファイルで、TASK-36〜39 をアーカイブしたとき (2026-12-17) と同じくオーナーにはその利用の想定があまりなく、残る Markdown の文書でも今は用途が思い浮かばない。必要になったら backlog task restore で戻す。
<!-- SECTION:NOTES:END -->
