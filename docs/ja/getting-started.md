# はじめに

tnpm は Rust 製の npm 互換パッケージマネージャーです。速度とシンプルさを重視しています。

## インストール

Linux / macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/taisan11/tnpm/main/install.sh | sh
```

Windows（PowerShell、x64）:

```powershell
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

インストーラーは最新の安定版を取得して配置します。詳しくは [インストール](installation.md) を参照してください。

## クイックスタート

```sh
tnpm init -y                 # package.json を作成
tnpm install                 # 依存をインストール
tnpm add react               # 依存を追加
tnpm add jsr:@luca/cases     # JSR パッケージを追加
tnpm add typescript -D       # 開発用依存として追加
tnpm run build               # スクリプトを実行
tnpm x tsc --version         # ローカルのコマンドを実行
tnpm outdated                # 更新可能な依存を表示
tnpm update                  # 依存を更新
```

`tnpm build` のように組み込みコマンドではない名前は、`package.json` の同名スクリプトを実行します。スクリプトがなければ `node_modules/.bin` の同名コマンドを実行します。組み込みコマンドと同じ名前のスクリプトは `tnpm run install` のように `run` を付けて実行してください。

## 既定の動き

- **lockfile**: `tnpm-lock.json` を読み書きします。npm の `package-lock.json` は使いません。
- **配置**: 既定ではプロジェクトが必要とする依存だけが見える形（`isolated`）でインストールします。従来の巻き上げ配置は `tnpm install --node-linker=hoisted` で選べます。
- **依存スクリプト**: 依存パッケージのインストールスクリプトは、信頼したものだけ実行します。詳しくは [セキュリティと診断](security-and-diagnostics.md) を参照してください。
- **新しいバージョン**: 公開から 12 時間未満のバージョンは既定で使いません。`minimum-release-age=0` で無効にできます。

## 次に読むもの

- [インストール](installation.md)
- [コマンド一覧](reference/cli/index.md) / [CLI リファレンス](cli.md)
- [package.json](reference/package-json.md) / [.npmrc](reference/npmrc.md)
- [workspaces と依存ソース](dependency-sources.md)
- [認証と公開](publishing.md)
- [ランナー](runner.md) / [TypeScript ツールチェーン](toolchain.md)
- [対応範囲と制限](compatibility.md)
