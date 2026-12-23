---
id: TASK-49
title: CLI と翻訳メモリを Windows で確かめる
status: To Do
assignee: []
created_date: '2026-12-23T23:04:13Z'
labels: []
dependencies:
  - TASK-34
  - TASK-33
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: task
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
2026-12-24 オーナー判断で、TASK-34 (CLI) と TASK-33 (翻訳メモリ) は macOS で受入条件を満たせば完了とし、Windows での確認をこのタスクに分けた。CLI は配布物への同梱、コンソールの入出力、改行コード、Ctrl+C での翻訳エンジンの終了が OS に依存する。翻訳メモリは解析と SQLite が中心で OS に依存しないはずだが、既存の履歴ファイルを新しい形へ移す処理を実際の Windows のファイルで確かめる。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 NSIS インストーラーで入れたフォルダーに CLI があり、アプリが起動していなくても、アプリがダウンロードしたモデルで翻訳できる
- [ ] #2 ファイル・標準入力・標準出力のどれでも訳せて、日本語が化けない。PowerShell とコマンドプロンプトで注意が要ることがあれば README に書いている
- [ ] #3 CRLF と BOM 付きのファイルを訳すと、訳文のファイルも同じ改行と BOM になる
- [ ] #4 翻訳中に Ctrl+C で止めると llama-server.exe が残らない。強制終了で残ったものは次の CLI かアプリの起動で終了する
- [ ] #5 モデルが無いときと引数が誤っているときに、標準エラーへ理由を出して 0 以外の終了コードで終わる
- [ ] #6 翻訳メモリが、バージョンアップ前の履歴ファイルを引き継いだ状態で macOS と同じに動く
- [ ] #7 cargo test・clippy と pnpm test が Windows で通る
<!-- AC:END -->
