---
id: TASK-45
title: Cmd+, (Windows は Ctrl+,) で設定を開く
status: To Do
assignee: []
created_date: '2026-12-20T01:53:25Z'
labels: []
dependencies: []
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: feature
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
設定画面は今、メイン画面の下の行の設定ボタンからしか開けない (doc-1 §8.5)。macOS のアプリは Cmd+, で設定を開くのが慣習で、利用者もキーボードから開きたいと望んでいる (2026-12-20 オーナー要望)。Windows では同じ位置づけで Ctrl+, にする。設定画面を別ウィンドウにするタスクとは独立に進められるが、そちらが先に入っていれば、このショートカットが開く先はその別ウィンドウになる。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 macOS では Cmd+, で、Windows では Ctrl+, で設定画面が開く
- [ ] #2 原文・訳文の入力欄にフォーカスがあるときも同じショートカットで開き、入力欄の内容は変わらない
- [ ] #3 設定画面が既に開いているときに押しても 2 つ目は開かず、開いている設定画面が前面に出る
- [ ] #4 macOS ではアプリのメニューに「設定…」があり、ショートカットとして Cmd+, が表示される
- [ ] #5 doc-1 §8.1 のショートカットの一覧にこのショートカットを書いている
<!-- AC:END -->
