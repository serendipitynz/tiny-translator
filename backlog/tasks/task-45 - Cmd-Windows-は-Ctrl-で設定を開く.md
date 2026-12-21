---
id: TASK-45
title: Cmd+, (Windows は Ctrl+,) で設定を開く
status: In Review
assignee: []
created_date: '2026-12-20T01:53:25Z'
updated_date: '2026-12-21T01:18:48Z'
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
- [x] #1 macOS では Cmd+, で、Windows では Ctrl+, で設定画面が開く
- [x] #2 原文・訳文の入力欄にフォーカスがあるときも同じショートカットで開き、入力欄の内容は変わらない
- [x] #3 設定画面が既に開いているときに押しても 2 つ目は開かず、開いている設定画面が前面に出る
- [x] #4 macOS ではアプリのメニューに「設定…」があり、ショートカットとして Cmd+, が表示される
- [x] #5 doc-1 §8.1 のショートカットの一覧にこのショートカットを書いている
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. macOS: menu.rs のアプリのメニューに「Settings…」(Cmd+,) を About の後に足す (メニューは英語のまま、2026-12-21 オーナー判断)。押されたら bring_up でウィンドウを前面に出し (隠れていれば常駐からの開き直しと同じく翻訳エンジンを先に起動)、画面へ open-settings を送る。
2. Windows: 画面の keydown (capture) で Ctrl+, を受け、preventDefault して設定画面を開く。macOS では画面で受けない (メニューが受ける。画面で preventDefault するとメニューに届かない)。判定は shortcuts.ts に足してテストする。
3. 画面: 設定画面が開いていれば何もしない (2 つ目を開かない)。翻訳履歴が開いていれば、その上に設定画面を開く。Cmd+Q の注意が出ている間は開かない (注意の後ろに設定画面が出てフォーカスを取るため)。
4. doc-1 §8.1 のショートカット、§8.5 の開き方、§5.1 TASK-46 のメニューの記述を更新する。
5. pnpm test / lint / cargo test・clippy を通し、macOS で pnpm tauri build --bundles app して System Events から Cmd+, を送り確かめる。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
macOS はアプリのメニューに「Settings…」(Cmd+,) を足し、Windows は画面の keydown (capture) で Ctrl+, を受ける形にした。項目名は英語のメニューに揃えて「Settings…」とした (2026-12-21 オーナー判断。AC#4 の「設定…」をこの項目と読む)。

- macOS で画面の keydown でも Cmd+, を受けない理由: WKWebView では画面が既定の動作を止めるとメニューに届かず、両方で受けると経路が二重になる。メニューの項目ならキーでもクリックでも同じ経路を通る。
- メニューの項目は bring_up (2 回目の起動と同じ前面化) を呼んでから open-settings を送る。常駐で隠したウィンドウでも、Dock のアイコンがある間はメニューが使えるため。launched-again は送らないので起動時のクリップボード翻訳は走らない。
- 翻訳履歴の上には開き、Cmd+Q の注意の間は開かない。前者はメニューがモーダルにかかわらず選べることに揃えた。後者は注意の後ろに設定画面が出てフォーカスを取るため。
- listen の後始末を clipboard.ts から src/lib/events.ts に移し、settings.ts の onOpenSettings と共有した。

確認 (MacBook Air M2、macOS 26.7.3、pnpm tauri build --bundles app、System Events とアクセシビリティ、詳細は doc-1 §8.5「Cmd+, で開く」):
- AC#4: メニューの「Settings…」の AXMenuItemCmdChar が ","、AXMenuItemCmdModifiers が 0 (Cmd のみ)。
- AC#2: 原文欄にフォーカスがある状態で Cmd+, で開き、原文は変わらなかった。IME の変換中は開かず、確定後に開いた。
- AC#3: 開いたまま Cmd+, を押してもダイアログは 1 つで、書き換え中の下書きも残った。隠したウィンドウからはメニューでも Cmd+, でもウィンドウが出て開き、llama-server が起動した。
- AC#5: doc-1 §8.1 のショートカットに追記し、§8.5 と §5.1 も更新した。
- pnpm test (124 件)、pnpm lint、pnpm check、biome check、cargo clippy --all-targets、cargo fmt --check、cargo test (270 件) が通った。

AC#1 は Windows の Ctrl+, を実機で確かめていないので未チェック (判定は shortcuts.test.ts の単体テストだけ)。手で押したキーも確かめていない。

Windows の確認 (2026-12-21、利用者が Windows 機で pnpm tauri dev を起動し、Ctrl+, を手で押した):
- AC#1: 原文欄に文を入れて Ctrl+, で設定画面が開き、閉じた後の原文は変わらなかった (AC#2 も Windows で成り立った)。
- IME の変換中は開かず、確定後に開いた。
- AC#3: 開いたまま押しても 2 つ目は開かず、翻訳しないキーの書き換えも残った。
- 翻訳履歴の上に開き、Escape で翻訳履歴に戻った。訳文欄や余白にフォーカスがあるときも開いた。
<!-- SECTION:NOTES:END -->
