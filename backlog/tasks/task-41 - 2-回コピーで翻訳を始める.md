---
id: TASK-41
title: 2 回コピーで翻訳を始める
status: To Do
assignee: []
created_date: '2026-12-07T22:51:59Z'
labels: []
dependencies:
  - TASK-40
references:
  - https://github.com/tanakh/plamo-translate-desktop
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
起動時のクリップボード翻訳 (doc-1 §6.3) で訳すには、コピーした後にアプリを起動し直す (または Dock から開き直す) 操作が要る。どのアプリでもテキストを選んで Cmd+C (Windows では Ctrl+C) を素早く 2 回押せば、ウィンドウが前面に出てその文を訳すようにしたい (2026-12-08 オーナー要望。tanakh/plamo-translate-desktop 0.6.0 の「2 回コピーで翻訳する」と同じ操作)。キーボードではなくクリップボードの変化を見れば、アクセシビリティなどの権限は要らない。plamo-translate-desktop は、macOS では `NSPasteboard` の `changeCount` を 40 ms ごとに読み、Windows では `AddClipboardFormatListener` の通知を受け、500 ms 以内に 2 回変わったときだけ中身を読む (`crates/desktop/src/clipboard.rs`)。`changeCount` を読むだけならペーストの確認は出ないが、中身を読むと出うる。2 回コピーでの読み取りを、§6.3 の起動時と同じく `accessBehavior` が `AlwaysAllow` のときだけにするか、[貼り付け] ボタンと同じく常に読むかは、着手時にオーナー判断を得る。ウィンドウを閉じた後も監視を続けるには常駐 (TASK-40) が要る。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 設定で有効にすると、他のアプリで Cmd+C (Windows では Ctrl+C) を素早く 2 回押したとき、ウィンドウが前面に出て、クリップボードの文を原文欄に入れて翻訳を始める
- [ ] #2 1 回だけのコピー、間隔の空いた 2 回のコピー、アプリ自身のコピーボタンによる書き込みでは翻訳を始めない
- [ ] #3 前回訳した文と同じ文でも、2 回コピーされれば訳す
- [ ] #4 翻訳エンジンが解放されているときは起動してから訳し、テキスト以外を 2 回コピーしたときは何もしない
- [ ] #5 2 回とみなす間隔、監視の方式、macOS で accessBehavior ごとに読むかどうかを doc-1 §6 に書き、macOS と Windows の実機で確かめている
- [ ] #6 2 回コピーの判定 (間隔の境界、1 回のコピーでクリップボードが複数回変わるアプリ、3 回目のコピー) をテストで確かめている
<!-- AC:END -->
