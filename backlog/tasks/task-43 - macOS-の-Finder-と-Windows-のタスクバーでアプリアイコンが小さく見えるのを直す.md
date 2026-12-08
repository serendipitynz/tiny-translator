---
id: TASK-43
title: macOS の Finder と Windows のタスクバーでアプリアイコンが小さく見えるのを直す
status: Done
assignee: []
created_date: '2026-12-08T22:06:01Z'
updated_date: '2026-12-08T23:04:00Z'
labels: []
dependencies: []
references:
  - backlog/tasks/images/task-43-after.png
type: bug
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
アプリアイコンが、macOS の Finder と Windows のタスクバーで他のアプリより小さく見える (2026-12-09 オーナー指摘)。macOS の Dock では期待どおりに見えている。

## macOS: Finder で灰色の台に載る

Finder のリスト表示で、tiny-translator のアイコンだけが灰色の角丸の台に縮めて載っている (snz-studio は載っていない)。

![Finder のリスト表示](images/task-43-finder-list.png)

原因: 絵柄の角の丸みが Apple の標準の角丸より大きい。macOS 26 は輪郭がシステムの角丸と一致しないアイコンを古い形式とみなし、灰色の台に縮めて載せる。余白の量 (1024px の枠に 824px の絵柄、四辺 100px の透明) は snz-studio・Figma・Discord と同じで、問題ではない。

- snz-studio: 824px の絵柄を半径 185px の角丸で切り抜いている。1024px の画像の対角線上で、絵柄は 154px から始まる。
- tiny-translator: 角の半径がおよそ 225px で、絵柄は 166px から始まる。

左が snz-studio、右が tiny-translator の 1024px の画像:

![角の丸みの比較](images/task-43-corner-radius.png)

snz-studio も同じ問題を、絵柄を 824px・半径 185px の角丸で切り抜いて解決している (snz_studio リポジトリのコミット f93f8c2)。

## Windows: 枠の中に余白がある

タスクバーとデスクトップのショートカットで、VS Code や Fork より一回り小さい。

![Windows のタスクバーとデスクトップ](images/task-43-windows-taskbar.png)

原因: icon.ico も macOS 向けの余白入りの app-icon.png から `pnpm tauri icon` で作られており、各サイズで絵柄が枠の約 80% しかない (24px の枠で 2〜22px、256px の枠で 25〜231px)。Windows のアプリアイコンは枠いっぱいに描くのが普通で、余白は要らない。Windows は角丸の形を判定しないので、今の丸みのままでよい。

Tauri は Windows で icon.ico を exe のアイコン、ウィンドウのアイコン (タスクバー) に使い、通知領域のアイコンも `default_window_icon()` で同じものを使う (background.rs)。

## 経緯

app-icon.png はコミット 94a1b8b で、オーナーの絵柄 (枠いっぱいに描かれたもの) を 1024px の枠に 824px で置いて作った。macOS の Dock で他のアプリより大きく見えるのを避けるためだった。このとき macOS 26 の角丸の判定と、Windows の慣習は考えていなかった。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 macOS 26 の Finder のリスト表示とアイコン表示で、灰色の台に載らず、snz-studio など他のアプリと同じ大きさで表示される
- [x] #2 macOS の Dock での表示が今と変わらない (他のアプリと同じ大きさで、灰色の台に載らない)
- [x] #3 Windows のタスクバー・デスクトップのショートカット・通知領域で、アイコンが VS Code などの他のアプリと同じくらい枠いっぱいに表示される
- [x] #4 `src-tauri/icons/` の生成物が、どの元画像からどう作られたかをリポジトリ内から辿れる
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 今の app-icon.png の 824px の絵柄 (四辺 100px の内側) を元に、2 つの元画像を作る。
   - macOS 用 (app-icon.png を置き換え): 絵柄を 4.5% 拡大して、824px・半径 185px の角丸で切り抜き、1024px の枠の中央に置く。snz-studio (コミット f93f8c2) と同じ形。2026-12-09 オーナー判断 (A 案)。
   - Windows 用 (app-icon-windows.png を追加): 絵柄を透明の余白なしで 1024px の枠いっぱいに置く。角の丸みは元のまま。
2. scripts/generate-icons.sh を足す。macOS 用の元画像から `pnpm tauri icon` で全部を作り、Windows だけが使うもの (icon.ico・Square*Logo.png・StoreLogo.png) を Windows 用の元画像から作り直したもので上書きし、モバイル向けの出力は消す。
3. README の開発の節に、2 つの元画像と生成スクリプトを書く。
4. 生成物を測る: icns の各サイズが snz-studio と同じ輪郭か、ico の各サイズで絵柄が枠いっぱいか。
5. .app をビルドして Finder のリスト表示・アイコン表示と Dock で確かめる。Windows はオーナーの実機で確かめる。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
実装の判断:
- macOS 用の app-icon.png は、絵柄を 4.5% 拡大してから 824px・半径 185px の角丸で切り抜いた (A 案、2026-12-09 オーナー判断)。元の絵柄は角の丸みが大きく (半径およそ 225px)、そのまま切り抜くと四隅に透明の隙間が残る。4.5% は四隅の隙間がちょうど埋まる倍率で、代わりに上下左右の縁のふくらみが十数 px 削られる。四隅を周りの色で埋める案 (B 案) も試したが、角が暗く濁ったので採らなかった。
- Windows 用の app-icon-windows.png は、元の絵柄 (今の app-icon.png の四辺 100px の内側、824px) を 1024px の枠いっぱいに拡大した。オーナーの元の絵柄 (枠いっぱいに描かれた原画) はリポジトリに無いので、824px から作った。.ico の最大は 256px なので画質は落ちない。
- Windows が読むファイル (icon.ico・Square*Logo.png・StoreLogo.png) だけを Windows 用の元画像から作り、ほか (icns と PNG) は macOS 用の元画像から作る。手順は scripts/generate-icons.sh にまとめ、README の開発の節に書いた。`pnpm tauri icon` が出すモバイル向けの出力は、モバイルの対象が無いので今までどおり消す。
- 2 つの元画像を作った変換 (切り抜きと拡大) は一度きりの作業なのでスクリプトに残していない。手で描き直すときは、元画像を直接差し替えて generate-icons.sh を流す。

確かめたこと:
- icon.icns の 16@2x〜512@2x の各サイズで、アルファの輪郭が snz-studio の iconfile.icns と 1px も違わない (差が 64 を超える画素が 0)。(AC#1)
- インストール済みの tiny-translator.app を複製して icon.icns だけを差し替え、NSWorkspace.icon(forFile:) で 32pt と 128pt に描いた (Finder と同じ Icon Services の描画)。今のアイコンは 32pt で灰色の台に縮めて載るが、新しいアイコンは 32pt・128pt とも台に載らず、snz-studio と同じ大きさになる (images/task-43-after.png: 上から今のもの、新しいもの、snz-studio)。(AC#1・#2)
- icon.ico の 16・24・32・48・64・256px の各サイズで、絵柄が枠いっぱい (外接矩形が 0〜サイズ) になった。今までは約 80% だった。Square44x44Logo.png も同じ。
- pnpm lint・pnpm test (17 files / 114 tests) が通る。

確かめていないこと:
- Windows の実機でのタスクバー・デスクトップのショートカット・通知領域の見た目 (AC#3)。オーナーの Windows 機で、この PR のビルドを入れて確かめてもらう。
- 本物の Finder と Dock での見た目。Icon Services の描画で確かめたが、ビルドした .app を /Applications に入れての確認はしていない。macOS はアイコンをキャッシュするので、反映されないときはアプリを入れ直す。

Windows の実機で確かめたこと (2026-12-09、AC#3):
- このブランチ (b01c1f0) で `pnpm tauri build --bundles nsis` を流し、できたインストーラを Windows 11 の実機に入れた (入っていた v0.1.0 に上書き)。
- タスクバー: VS Code など隣のアプリと同じ大きさで、枠いっぱいに表示される。修正前 (images/task-43-windows-taskbar.png) のように一回り小さくならない。
- デスクトップのショートカット: Fork と同じ大きさで、余白なく表示される。
- 通知領域: 常駐をオンにすると、隠れているインジケーターの中で他のアプリのアイコンと同じ大きさで表示される。
- 上の「確かめていないこと」のうち、Windows の実機での見た目はこれで確かめた。本物の Finder と Dock での見た目は引き続き確かめていない。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
アプリアイコンの元画像を macOS 用と Windows 用の 2 つに分けた (PR #37)。
- macOS: app-icon.png の絵柄を 824px・半径 185px の角丸 (snz-studio と同じ形) で切り抜き、macOS 26 の Finder で灰色の台に縮めて載らないようにした。Dock での大きさは変わらない。
- Windows: app-icon-windows.png (余白なし) から icon.ico・Square*Logo.png・StoreLogo.png を作り、タスクバー・デスクトップ・通知領域で枠いっぱいに表示されるようにした。
- 生成手順は scripts/generate-icons.sh と README の開発の節にある。

確かめたこと: icns の輪郭が snz-studio と一致、ico の各サイズが枠いっぱい、Icon Services の描画で Finder の台に載らないこと、Windows 11 の実機でタスクバー・デスクトップ・通知領域の見た目。
残り: 本物の Finder と Dock での見た目は、ビルドした .app を入れて確かめていない。
<!-- SECTION:FINAL_SUMMARY:END -->
