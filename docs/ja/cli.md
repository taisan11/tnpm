# CLI リファレンス

コマンドとオプションの一覧です。使い方の例は [コマンド一覧](commands.md)、用途別の説明は [コマンドリファレンス](reference/cli/index.md) を参照してください。

```text
tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]
```

引数なし、または `--help` / `-h` でヘルプを表示します。`--version` / `-V` で tnpm のバージョンを表示します。

## 引数の書き方

- オプションは `--registry URL` と `--registry=URL` のどちらでも指定できます。
- 真偽値のオプションは `--ignore-scripts=false` のように値を指定でき、`--no-ignore-scripts` のような否定形も使えます。
- `--@scope:registry=URL` のように、設定ファイルと同じキーをコマンドラインから指定できます。
- `run` / `exec` / `create` は、対象の名前より後ろの引数をそのまま実行するコマンドに渡します。tnpm のオプションは対象より前に書いてください。
- `--` より後ろはすべて実行するコマンドへの引数になります。

```sh
tnpm run --ignore-scripts build -- --watch
tnpm build --watch
tnpm exec --package=typescript -- tsc --version
tnpm create vite my-app --template react
tnpm ls --depth=1 --json
```

## コマンド

| コマンド | 内容 |
| --- | --- |
| `install [PACKAGE...]`（`i` / `add`） | 依存をインストール・追加 |
| `ci`（`ic` / `clean-install`） | lockfile どおりにクリーンインストール |
| `uninstall PACKAGE...`（`remove` / `rm`） | 依存を削除 |
| `update [PACKAGE...]`（`u` / `up`） | 依存を更新 |
| `outdated [PACKAGE...]` | 更新可能な依存を表示 |
| `prune` | 不要な依存を削除 |
| `ls [PACKAGE...]`（`list`） | インストール済みの依存を表示 |
| `explain QUERY...`（`why`） | 依存の経路と理由を表示 |
| `audit` | 脆弱性を確認 |
| `verify` | ファイルの改ざんを確認 |
| `rebuild [QUERY...]`（`rb`） | ビルドスクリプトを再実行 |
| `fund` | 支援先 URL を表示 |
| `run [SCRIPT] [ARGS...]` | スクリプトやファイルを実行 |
| `exec [OPTIONS] [COMMAND] [ARGS...]`（`x`） | コマンドを実行 |
| `create [OPTIONS] NAME [ARGS...]` | `create-NAME` を実行 |
| `init [PATH]` | `package.json` を作成 |
| `version [RELEASE]` | バージョンを表示・更新 |
| `view [PACKAGE] [FIELD...]`（`v` / `info` / `show`） | レジストリの情報を表示 |
| `get [KEY...]` | 設定を表示 |
| `login` / `adduser` / `logout` / `whoami` | 認証 |
| `pack [DIRECTORY]` / `publish [DIRECTORY]` | 梱包・公開 |
| `dist-tag <ls\|add\|rm>` | タグを操作 |
| `cache [rm]` | キャッシュを表示・削除 |
| `upgrade` | tnpm を更新 |
| `alias <create\|delete>` | `npm` のエイリアスを設定 |

## 共通オプション

| オプション | 説明 |
| --- | --- |
| `-h`, `--help` | ヘルプを表示 |
| `-V`, `--version` | tnpm のバージョンを表示 |
| `--json` | 結果を JSON で出力 |
| `--registry URL` | レジストリの URL |
| `--userconfig PATH` | user `.npmrc` の場所 |
| `--globalconfig PATH` | global `.npmrc` の場所 |
| `--prefix PATH` | プロジェクトディレクトリ（`-g` ではインストール先） |
| `--color[=auto\|always\|never]` / `--no-color` | 色の出力 |
| `--loglevel LEVEL` | ログレベル（`silent` / `error` / `warn` / `notice` / `http` / `info` / `verbose` / `silly`） |
| `--silent` / `--quiet` / `--verbose` | ログレベルの別名 |
| `--no-progress` | 進捗を表示しない |
| `--no-cache` | キャッシュを使わない |
| `--offline` | ネットワークに接続しない |
| `--package-import-method METHOD` | hoisted 配置の取り込み方法 |

## インストールと依存関係

| オプション | 説明 |
| --- | --- |
| `-D`, `--save-dev` | `devDependencies` に追加 |
| `-O`, `--save-optional` | `optionalDependencies` に追加 |
| `-P`, `--save-prod` | `dependencies` に追加 |
| `-E`, `--save-exact` | バージョンを固定 |
| `--save-prefix PREFIX` | 保存するバージョンの接頭辞（既定 `^`） |
| `--no-save` | `package.json` と lockfile を保存しない |
| `--package-lock-only` | `tnpm-lock.json` だけを更新 |
| `--omit TYPES` | `dev` / `optional` / `peer` / `prod` を配置しない |
| `--include TYPES` | `--omit` や `--production` を打ち消す |
| `--no-optional` | optional 依存を配置しない |
| `--only prod\|dev` | 開発用または本番用の依存だけを配置 |
| `--production` | dev 依存を配置しない |
| `--ignore-scripts` | スクリプトを実行しない |
| `--trust PACKAGE` | 依存スクリプトの許可を追加 |
| `--legacy-peer-deps` | peer を自動解決しない |
| `--strict-peer-deps` | peer の不一致をエラーにする |
| `-f`, `--force` | strict でも peer の不一致を警告にする |
| `--node-linker hoisted\|isolated` | 配置方式 |
| `--install-strategy hoisted\|nested\|shallow\|linked` | 配置方式の別名 |
| `--store-dir PATH` | 共有ストアの場所（絶対パス） |
| `--minimum-release-age MINUTES` | 新しいバージョンを使わない時間（分） |
| `--advisory-check off\|on\|required` | マルウェア確認の設定 |
| `--security-scanner PACKAGE` | セキュリティスキャナー |
| `--build-sandbox` / `--no-build-sandbox` | ビルドのサンドボックス |
| `--engine node\|bun` | 実行エンジン |
| `--engine-strict` | `engines` の不一致をエラーにする |
| `-g`, `--global` | グローバルインストール |
| `-a`, `--all` | `ls` で全依存、`prune` で `node_modules` 全体 |
| `--depth N` | `ls` の深さ |
| `--latest` | `update` で最新版に更新 |
| `--plain` | `outdated` を枠・色なしで表示 |

## 実行と workspace

| オプション | 説明 |
| --- | --- |
| `--if-present` | スクリプトがなくても成功 |
| `-w NAME` / `--workspace NAME` | workspace を選択 |
| `--workspaces` / `-r` / `--recursive` | すべての workspace を選択 |
| `--filter` / `-F SELECTOR` | workspace を絞り込む |
| `--parallel` | workspace を並列実行 |
| `--concurrency N` | 並列数を指定 |
| `--topological` | 依存先から順に実行 |
| `-p`, `--package PACKAGE` | `exec` / `create` で使うパッケージ |
| `-c`, `--call COMMAND` | `exec` / `create` で実行するコマンド |
| `--preid ID` | `version` の prerelease 識別子 |
| `--no-git-tag-version` | `version` で Git 操作をしない |
| `--allow-same-version` | 同じバージョンへの更新を許可 |

## 認証・公開

| オプション | 説明 |
| --- | --- |
| `--auth-type web\|legacy` | ログイン方法 |
| `--scope @team` | ログインに使うスコープ |
| `--otp CODE` | ワンタイムパスワード |
| `--tag TAG` | 公開・タグの名前 |
| `--access public\|restricted` | 公開範囲 |
| `--dry-run` | 保存・送信しない |
| `--pack-destination PATH` | `pack` の保存先 |
| `--audit-level LEVEL` | `audit` が失敗する深刻度 |

## 対応する互換オプション

`--no-audit`、`--no-fund`、`--package-lock`、`--foreground-scripts`、`--bin-links`、`--install-links`、`--provenance`、`--prefer-offline`、`--prefer-online`、`--update-notifier`、`--save`、`--yes` などは受け付けます。効果がないものもあります。

## 関連ページ

- [コマンド一覧](commands.md)
- [出力と進捗](cli-output.md)
- [.npmrc](reference/npmrc.md)
