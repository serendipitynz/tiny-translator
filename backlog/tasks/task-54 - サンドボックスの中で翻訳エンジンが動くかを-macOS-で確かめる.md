---
id: TASK-54
title: サンドボックスの中で翻訳エンジンが動くかを macOS で確かめる
status: To Do
assignee: []
created_date: '2026-12-24T05:22:39Z'
labels: []
milestone: m-6
dependencies: []
references:
  - >-
    https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html
  - https://developer.apple.com/app-store/review/guidelines/
  - https://v2.tauri.app/distribute/app-store/
documentation:
  - backlog/docs/doc-1 - tiny-translator-の設計.md
type: spike
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Mac App Store のアプリは App Sandbox が必須である (App Review Guidelines 2.4.5 (i))。今のアプリは llama-server を子プロセスで起動して 127.0.0.1 で通信し、モデルを /usr/bin/curl で取得し、残ったエンジンの検出とメモリの表示に ps を使う。どれもサンドボックスの中での動作を確かめておらず、翻訳エンジンが動かなければ作りを大きく変えることになる。Mac App Store へ進むかを、実装の前に決めるための検証である。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 App Sandbox を有効にして署名した .app と、サンドボックスを継承させた llama-server で、Metal を使った翻訳ができるかを記録している
- [ ] #2 サンドボックスの中で、curl によるモデルの取得、ps と kill による残ったエンジンの検出と終了、メモリの表示が動くかを個別に記録している
- [ ] #3 常駐・Dock アイコンの非表示・2 回コピー・起動時のクリップボード翻訳が動くかを記録している
- [ ] #4 同梱の CLI をサンドボックスの下でどう扱えるか (ターミナルからの起動、ファイルの読み書き、モデルの共有) を記録している
- [ ] #5 必要な entitlement と、それぞれが要る理由を記録している
- [ ] #6 モデルの初回ダウンロードと審査指針 2.4.5 (iv)・2.5.2・4.2.3 (ii) の関係を整理し、Mac App Store へ進むかをオーナーが決めて doc-1 に記録している
<!-- AC:END -->
