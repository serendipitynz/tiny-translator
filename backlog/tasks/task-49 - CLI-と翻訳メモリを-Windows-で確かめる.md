---
id: TASK-49
title: CLI と翻訳メモリを Windows で確かめる
status: In Review
assignee: []
created_date: '2026-12-23T23:04:13Z'
updated_date: '2026-12-24T00:24:00Z'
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
- [x] #1 NSIS インストーラーで入れたフォルダーに CLI があり、アプリが起動していなくても、アプリがダウンロードしたモデルで翻訳できる
- [x] #2 ファイル・標準入力・標準出力のどれでも訳せて、日本語が化けない。PowerShell とコマンドプロンプトで注意が要ることがあれば README に書いている
- [x] #3 CRLF と BOM 付きのファイルを訳すと、訳文のファイルも同じ改行と BOM になる
- [x] #4 翻訳中に Ctrl+C で止めると llama-server.exe が残らない。強制終了で残ったものは次の CLI かアプリの起動で終了する
- [x] #5 モデルが無いときと引数が誤っているときに、標準エラーへ理由を出して 0 以外の終了コードで終わる
- [x] #6 翻訳メモリが、バージョンアップ前の履歴ファイルを引き継いだ状態で macOS と同じに動く
- [x] #7 cargo test・clippy と pnpm test が Windows で通る
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Windows の実機で cargo test・clippy・fmt と pnpm check・lint・test を実行する
2. 製品名と識別子を変えた NSIS インストーラーを作って入れ、普段のアプリと分ける。CLI は識別子が固定なので、普段のアプリがダウンロードしたモデルをそのまま使う
3. 入れたフォルダーの CLI で、ファイル・標準入力・標準出力を PowerShell 7・Windows PowerShell 5.1・コマンドプロンプトから訳し、バイト列で文字化け・改行・BOM を確かめる
4. 読み込み中と翻訳中の Ctrl+C、強制終了の後の CLI とアプリの起動で、llama-server.exe が残らないことを確かめる
5. モデルが無いとき (APPDATA を差し替える) と引数の誤りの終了コードと標準エラーを確かめる
6. 普段の履歴ファイル (バージョンアップ前) のコピーをアプリに引き継がせ、翻訳メモリを macOS と同じ項目で確かめる
7. 見つかった不具合を直し、README と doc-1 §9.1・§15・§11 に結果を書く
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 判断
- 普段のアプリを上書きしないように、製品名と識別子を変えた NSIS インストーラーで確かめた。CLI の識別子は固定なので、普段のアプリがダウンロードしたモデルをそのまま使った。
- 残った翻訳エンジンの照合は、起動に使ったパスと Windows が返す実体のパスの比較だったので、インストール先がジャンクションの先にあると一致せず、終了しないまま PID ファイルだけを消していた。両方の実体を求めてから比べるように直し、ジャンクションのテストを足した (直す前の照合ではテストが失敗する)。通常のインストール先では、直す前でも終了していた。

## 確認 (Windows 11、RTX 5060 Ti、2B Q4_K_M)
- AC #1: インストーラーで入れたフォルダーに CLI (約 3.7 MB) があり、アプリが起動していない状態で訳せた。
- AC #2: コマンドプロンプト・PowerShell 7.6・Windows PowerShell 5.1 で、コードページ 932 のコンソールから、出力のバイト列を確かめた。FILE と -o はどれも正しい。PowerShell 7 で訳文を変数に入れるときと、5.1 の `|` と `>` には注意が要り、README (英・日) に書いた。
- AC #3: CRLF と BOM のある Markdown と CRLF の JSON で、訳文のファイルも同じになった。
- AC #4: 3 つのシェルで、翻訳中の Ctrl+C の後に翻訳エンジンは残らなかった (コマンドプロンプトと PowerShell 7 では読み込み中も時間を測った)。たいてい 0.5 秒以内に終わり、1 回だけ約 5 秒かかった。強制終了で残ったものは、次の CLI とアプリの起動のどちらでも終了した。
- AC #5: モデル無し・無いファイル・UTF-8 でない原文・書けない出力先は 1、引数の誤りは 2 で終わり、標準エラーに理由が出た。
- AC #6: 普段の履歴ファイル (スキーマ 1、37 件) のコピーを引き継ぎ、doc-1 §9.1 の macOS の項目を画面から操作して同じ結果になった。元の履歴ファイルは変えていない。
- AC #7: cargo test 269 件 (macOS だけのテスト 33 件は対象外)・clippy・fmt、pnpm check・lint・test (135 件) が通った。

## 見ていないこと
- 普段のアプリへの上書きインストールと、自動更新での入れ替え。
- アプリの起動での片付けは、識別子が違うので CLI の PID ファイルをアプリのデータの置き場所へ移して確かめた。
<!-- SECTION:NOTES:END -->
