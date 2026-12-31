# tnpm

Rust 製の軽量な npm 互換パッケージマネージャー。**npm との完全互換性よりも速度とシンプルさを優先**して開発しています。

## 特徴

- `package.json` の依存関係を解決し、`node_modules` と `tnpm-lock.json` を生成
- `npm:` エイリアス、`jsr:` パッケージ、`peerDependencies` に対応（npm の `package-lock.json` は読み書きしません）
- workspaces、`file:` / Git 依存、`overrides`、ユーザー領域へのグローバルインストールに対応
- 並列ダウンロード、メタデータキャッシュ、共有パッケージストアでインストールを高速化
- `isolated`（既定。ファイルのハードリンク＋依存ディレクトリリンク＋共有 `files-v1` ストア）と `hoisted` を切り替え可能。Windows は権限昇格不要の Junction を使用。`~/.npmrc` で全プロジェクト共通設定にも対応
- `run`、`exec`、`outdated`、`update`、`view`、`cache` などの CLI コマンドを提供
- `login` / `logout` / `whoami` と `pack` / `publish` / `dist-tag` に対応（[認証と公開](docs/ja/publishing.md)）
- 依存スクリプトの信頼リスト、ビルドサンドボックス（`--build-sandbox`）、`rebuild`、`why` / `explain`、`audit`、workspace の並列・依存順実行、`pnpm-workspace.yaml` と `--filter` / `-F` セレクタに対応
- 新規リリースを既定 12 時間待機（`minimum-release-age=720`）、既知マルウェアの OSV 照合（`advisory-check`）、Bun 互換セキュリティスキャナー（`security-scanner`）に対応
- `tnpm verify` でインストール後のファイル改ざんと共有ストアの整合性を検証
- JS / TS 直接実行の既定エンジンは Node.js（HTTP(S)・`jsr:`・`npm:` import に対応）。`--engine=bun` や `package.json` の `engines` で [Bun に切り替え](docs/ja/runner.md#エンジンの選択)可能
- TypeScript 7.1 プロジェクトでは `tnpm run` 内の `tsc` を tsrs へ自動切り替え（[ツールチェーン](docs/ja/toolchain.md)、互換性に制限あり）

## インストール

[GitHub Releases](https://github.com/taisan11/tnpm/releases) の最新安定版をインストールします。**取得した実行ファイルは公開されている `SHA256SUMS` で検証**します。

### Windows（PowerShell、x64）

```powershell
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

ユーザー専用の `%LOCALAPPDATA%\Programs\tnpm` にインストールし、**ユーザー環境変数の PATH に自動登録**します。管理者権限は不要です。

### Linux / macOS

```sh
curl -fsSL https://raw.githubusercontent.com/taisan11/tnpm/main/install.sh | sh
```

`~/.local/bin/tnpm` にインストールします。ディレクトリが PATH に含まれていない場合は、利用中のシェルの設定に追加してください。`curl` の代わりに `wget` でも実行できます（スクリプトを保存して `sh install.sh`）。

公式ビルドは Linux x86_64 / ARM64（glibc 2.35 以上）、macOS Apple Silicon、Windows x64 に対応します。Intel Mac はサポート対象外です。インストール先の変更、手動実行、ソースからのビルドは [インストールガイド](docs/ja/installation.md) を参照してください。

## 使い始める

```sh
tnpm init -y                 # package.json の作成
tnpm install                 # 既存プロジェクトの依存をインストール
tnpm add react               # 依存パッケージの追加
tnpm add jsr:@luca/cases     # JSR パッケージを追加
tnpm add typescript -D       # 開発用依存として追加
tnpm run build               # package.json のスクリプトを実行
tnpm build                   # 組み込みコマンドがなければスクリプト、なければローカル bin を実行
tnpm x tsc --version         # ローカル bin を実行（なければ取得）
tnpm outdated                # 更新可能な直接依存を表示
tnpm update                  # 宣言されたバージョン範囲内で更新
tnpm upgrade                 # tnpm 本体を最新安定版に更新
```

分離配置が既定です。従来の巻き上げ配置は `tnpm install --node-linker=hoisted` または `.npmrc` の `node-linker=hoisted` で選択できます。共有ストアの保存先は `store-dir=~/.tnpm/cache`（既定値）で変更できます。制限事項は [配置方式と共有ストア](docs/ja/install-and-lockfile.md) を参照してください。

詳しいコマンド、エイリアス、オプションは [コマンドリファレンス](docs/ja/commands.md)・[全オプション](docs/ja/cli.md) または `tnpm --help` を参照してください。

## npm との互換性

npm の一部コマンドと独自 lockfile をサポートしていますが、**完全なドロップイン置換ではありません**。依存スクリプトは既定で許可リスト制です。[対応範囲と制限](docs/ja/compatibility.md)・[workspaces と依存ソース](docs/ja/dependency-sources.md)・[信頼設定と依存調査](docs/ja/security-and-diagnostics.md) を確認してください。

## ドキュメント・開発

- [VitePress ドキュメント](docs/ja/index.md) / [ドキュメント一覧](docs/ja/README.md)
- [package.json リファレンス](docs/ja/reference/package-json.md) / [.npmrc リファレンス](docs/ja/reference/npmrc.md) / [用途別 CLI リファレンス](docs/ja/reference/cli/index.md)
- [インストール方法](docs/ja/installation.md) / [コマンド一覧](docs/ja/commands.md)
- [依存解決・lockfile](docs/ja/install-and-lockfile.md) / [キャッシュ](docs/ja/registry-cache.md)
- [アーキテクチャ](docs/ja/architecture.md) / [開発とテスト](docs/ja/development.md)
- [ベンチマーク](benchmarks/README.md) / [コーディングエージェント向けガイド](AGENTS.md)

ソースからのビルドには Rust 2024 edition 対応のツールチェーンが必要です。

```sh
cargo build --release
./target/release/tnpm --help
```
