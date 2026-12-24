<img src="src-tauri/icons/128x128@2x.png" alt="" width="128">

# tiny-translator

> English: [README.md](README.md)

PLaMo 3 Translate をローカルで動かす簡易翻訳デスクトップアプリ。設計は `backlog/docs/` の doc-1、
作業の単位は `backlog/tasks/` にある (Backlog.md で管理する)。画面は日本語と英語で表示できる。初めは OS に合わせ
(OS が日本語なら日本語、それ以外なら英語)、設定の「表示言語」で選べる。

## 前提

- Node.js 24 (`.node-version`) と pnpm 10 (`package.json` の `packageManager`)
- Tauri 2 が求める Rust ツールチェーン (macOS では Xcode の Command Line Tools も)
- Windows (x86_64) では、MSVC 向けの Rust (`x86_64-pc-windows-msvc`)、Visual Studio Build Tools の
  「C++ によるデスクトップ開発」、WebView2 ランタイム (Windows 10 以降は通常入っている)

## 翻訳エンジンとモデル

翻訳エンジン (llama-server) は Tauri の sidecar で、リポジトリには含めない。初めてビルドする前に、リポジトリのルートで
次を実行して `src-tauri/binaries/` へ作る (llama.cpp を `~/.cache/tiny-translator/` へ取得して静的にビルドする)。これが無いと `cargo` の
ビルド・テスト・clippy も失敗する。

macOS (Apple Silicon) では Metal 版を作る。CMake が要る。

```sh
./scripts/build-llama-server.sh
```

Windows (x86_64) では Vulkan 版を作る。前提の Visual Studio Build Tools の「C++ によるデスクトップ開発」に加えて
Vulkan SDK (`winget install KhronosGroup.VulkanSDK`) が要る。CMake は PATH に無ければ Visual Studio に同梱のものを使う。
できる exe は OS の DLL と GPU ドライバーが入れる `vulkan-1.dll` だけを読み込む (スクリプトが `dumpbin` で確かめる)。

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-llama-server.ps1
```

モデルの GGUF (既定は `plamo-3-translate-2b-Q4_K_M.gguf`) は、アプリの「モデルを入手」で Hugging Face の
`pfnet/plamo-3-translate-*-GGUF` から取得する (PLaMo Community License への同意と SHA-256 の照合を伴う)。
ネットワークの無い機械では、GGUF をアプリデータディレクトリの `models/` に手で置いてもよい
(macOS では `~/Library/Application Support/com.serendipitynz.tiny-translator/models/`、Windows では
`%APPDATA%\com.serendipitynz.tiny-translator\models\`。シンボリックリンクでもよい)。
翻訳エンジンのログは `llama-server.log` に出る (macOS では `~/Library/Logs/com.serendipitynz.tiny-translator/`、
Windows では `%LOCALAPPDATA%\com.serendipitynz.tiny-translator\logs\`)。

## コマンドラインからの翻訳

アプリには、ウィンドウを開かずにファイルか標準入力を訳す CLI `tiny-translator-cli` が付いている。モデル・翻訳先の優先順位・
翻訳しないキーはアプリの設定のものを使い、アプリが起動していなくても動く。モデルは先にアプリで入手しておく
(無いときは入手方法を示して失敗する)。

```sh
tiny-translator-cli --to ja -o README.ja.md README.md
git log -1 --format=%B | tiny-translator-cli --to ja
```

`--to` を省くと、翻訳先はアプリの優先順位で決まる。形式 (テキスト・Markdown・JSON・ARB・Apple .strings・HTML) は
ファイルの拡張子、次に原文の内容で判定し、`--format` で指定もできる。オプションと言語コードの一覧は `--help` に出る。
訳文は翻訳が終わってからまとめて書き出す。失敗したときは標準エラーに理由を出し、0 以外の終了コードで終わる。
CLI での翻訳はアプリの履歴に残らない。

CLI はインストールしたアプリの中にあり、PATH には入らない。

- macOS: `/Applications/tiny-translator.app/Contents/MacOS/tiny-translator-cli`。PATH の通ったディレクトリからリンクする。
  ```sh
  sudo ln -s /Applications/tiny-translator.app/Contents/MacOS/tiny-translator-cli /usr/local/bin/
  ```
- Windows: `%LOCALAPPDATA%\tiny-translator\tiny-translator-cli.exe`。このフォルダーを PATH に加える。入出力は UTF-8 なので、
  `FILE` と `-o` で指定すれば、どのシェルでも文字化けしない。`|` や `>` を使うときは、シェルごとに次の点に注意する。
  - コマンドプロンプト: `|`・`<`・`>` のどれもそのまま使える。
  - PowerShell 7.4 以降: `|` と `>` はそのまま使える。訳文を変数に入れるときや、ほかのコマンドレットへ渡すときは、先に
    `[Console]::OutputEncoding = [Text.UTF8Encoding]::new()` を実行する。日本語の Windows の既定 (コードページ 932) では文字化けする。
  - Windows PowerShell 5.1: `|` と `>` を使わない。渡した日本語は `?` になり、`>` で書いたファイルは UTF-16 になる。
    中身も文字化けしているので、UTF-8 に変換しても直らない。

CLI は自分用の翻訳エンジンを起動するので、アプリと同時に訳すとメモリを 2 つ分使う。

## ライセンスの表示

Built with PLaMo. 翻訳に使うモデル PLaMo 3 Translate は、Preferred Networks の
[PLaMo Community License](https://plamo.preferredai.jp/info/plamo-community-license-ja) で提供される。
アプリの「設定」の「ライセンス」から、条文の全文 (日本語版と英語版) と、使う人自身が守る条件
(業務での利用の登録、長文の公表物での明示、訳文を渡すときの表示、重要な決定での制限) の案内を開ける。

## 開発コマンド

リポジトリのルートで実行する。

```sh
pnpm install
pnpm tauri dev       # アプリを起動する (Vite の開発サーバーも立ち上がる)
pnpm check           # svelte-check (型と Svelte の検査)
pnpm lint            # biome lint
pnpm test            # vitest
pnpm build           # 画面を dist/ へビルドする
```

Rust 側は `src-tauri/` で実行する。

```sh
cargo clippy --all-targets -- -D warnings
cargo test
cargo fmt --check
```

`scripts/` には技術検証 (m-0) で使った計測用のスクリプトもあり、アプリのビルドとは独立している。

## 配布物

配布物は macOS (Apple Silicon) の `.dmg` と Windows (x86_64) の NSIS インストーラー (`*-setup.exe`) で、
GitHub Actions の `.github/workflows/release.yml` が作る (設計は doc-1 §13)。

- macOS の `.app` と `.dmg` は Developer ID で署名し、Apple の公証を受けている。
- Windows のインストーラーはコード署名していない。ブラウザーでダウンロードすると、よく使われていないファイルとして警告が出るので、
  「保存」の横のメニューから「保持する」、続けて「保持する」(英語版では Keep → Keep anyway) を選ぶ。そうして保存したインストーラーは、
  2026-11-11 の確認ではダブルクリックで警告なく始まった。開いたときに SmartScreen が「Windows によって PC が保護されました」を出したら、
  「詳細情報」から「実行」を選ぶ。インストール先は利用者ごとの `%LOCALAPPDATA%\tiny-translator\` で、管理者権限は要らない。
- どちらにもモデルは入っていない。初回に「モデルを入手」で取得する。
- 起動したときに 1 日 1 回まで新しいバージョンがあるかを確かめ、あれば画面で知らせる。「更新して再起動」で入れ替わる。
  確かめるのをやめるには、設定の「更新」で「新しいバージョンを自動で確認する」を外す (doc-1 §14)。
- 同梱するソフトウェアのライセンスは `THIRD-PARTY-LICENSES.txt` にあり、配布物にも入る
  (macOS は `.app` の `Contents/Resources/`、Windows はインストール先のフォルダー)。

### リリースの手順

1. `package.json`・`src-tauri/tauri.conf.json`・`src-tauri/Cargo.toml` の `version` をそろえて上げ、
   `src-tauri/` で `cargo update -p tiny-translator` を実行して `Cargo.lock` も合わせる。
2. `THIRD-PARTY-LICENSES.txt` を作り直す。このファイルは `Cargo.lock` のダイジェストを記録しているので、
   バージョンを上げただけでも古くなり、作り直すまで `pnpm test` が失敗する。
   ```sh
   cargo fetch --manifest-path src-tauri/Cargo.toml --target aarch64-apple-darwin --target x86_64-pc-windows-msvc
   node scripts/generate-third-party-licenses.mjs
   ```
3. 既定のブランチにマージしたら、そのコミットに `vX.Y.Z` のタグを付けて push する。
   ワークフローが下書きのリリースを作り、両 OS の配布物を検査してから置く。続けて更新物の署名を
   `tauri.conf.json` の公開鍵で検証し、`latest.json` を置く。
4. 下書きの配布物と自動生成のリリースノートを確かめて、手で公開する。下書きには `.dmg`・`*-setup.exe` のほかに、
   更新物 (`*.app.tar.gz` と両 OS の `.sig`) と `latest.json` がある。公開すると、インストール済みのアプリが次の確認で新しいバージョンを見つける
   (アプリは `releases/latest/download/latest.json` を読むので、下書きの間は届かない)。

ワークフローは macOS の署名と公証に 6 つのリポジトリシークレットを使う。初めて使う前に、Developer ID Application の証明書を
キーチェーンアクセスから `.p12` で書き出し、`.env.signing` (`.env.signing.example` を写して埋める) を用意して、次で登録する。

```sh
./scripts/setup-ci-signing-secrets.sh path/to/DeveloperID.p12
```

更新物には更新用の署名鍵 (minisign) で署名する。秘密鍵はオーナーの手元に保管し、失わないようにする。失うと、それ以降のバージョンを
インストール済みのアプリへ届けられない。初めて使う前に鍵を作り、公開鍵 (`.pub` の中身) を `src-tauri/tauri.conf.json` の
`plugins.updater.pubkey` に書き、秘密鍵とそのパスワードを 2 つのリポジトリシークレットに登録する。

```sh
pnpm tauri signer generate -w ~/.tauri/tiny-translator-updater.key
gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/tiny-translator-updater.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

更新物は `src-tauri/tauri.release.conf.json` (`createUpdaterArtifacts`) を渡したビルドだけが作るので、手元の `pnpm tauri build` に秘密鍵は要らない。
更新を手元で試すときは、別の識別子・ローカルの `latest.json` の URL・`"dangerousInsecureTransportProtocol": true` を `--config` で渡して古いバージョンと新しいバージョンを作り、
新しいバージョンの更新物を `scripts/write-updater-manifest.py` (`minisign` が要る) で `latest.json` にして、HTTP サーバーで配る。

手元の Mac で署名・公証した `.dmg` を作るときは、`.env.signing` を用意して `./scripts/macos-sign-build.sh` を実行する。
できた `.app` と `.dmg` は `scripts/macos-verify-gatekeeper.sh` が Gatekeeper の判定で確かめる。

## ライセンス

tiny-translator 本体は [MIT License](LICENSE) で配布する。配布物に同梱するソフトウェアのライセンスは
[THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) にある。翻訳に使うモデル PLaMo 3 Translate は本体にも配布物にも含まれず、
「モデルを入手」で取得したモデルには PLaMo Community License が適用される (「ライセンスの表示」の節を参照)。
