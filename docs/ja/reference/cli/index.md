# コマンド一覧

`tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]`

組み込みコマンドに一致しない最初の名前は、`package.json` のスクリプトとして実行されます。組み込みコマンドと同じ名前のスクリプトは `tnpm run install` のように指定します。

## コマンド

| コマンド | 別名 | 内容 |
| --- | --- | --- |
| [`install`](dependencies.md#install) | `i`、`add` | 依存をインストール・追加 |
| [`ci`](dependencies.md#ci) | `ic`、`clean-install` | lockfile どおりにクリーンインストール |
| [`uninstall`](dependencies.md#uninstall) | `remove`、`rm` | 依存を削除 |
| [`update`](dependencies.md#update) | `u`、`up` | 依存を更新 |
| [`outdated`](dependencies.md#outdated) | — | 更新可能な依存を表示 |
| [`prune`](dependencies.md#prune) | — | 不要な依存を削除 |
| [`run`](execution.md#run) | スクリプト名 | スクリプトやファイルを実行 |
| [`exec`](execution.md#exec) | `x` | コマンドやパッケージを実行 |
| [`create`](execution.md#create) | — | `create-NAME` を実行 |
| [`init`](execution.md#init) | — | `package.json` を作成 |
| [`ls`](inspection.md#ls) | `list` | インストール済みの依存を表示 |
| [`view`](inspection.md#view) | `info`、`show`、`v` | レジストリの情報を表示 |
| [`explain`](inspection.md#explain) | `why` | 依存の経路と理由を表示 |
| [`audit`](inspection.md#audit) | — | 脆弱性を確認 |
| [`verify`](inspection.md#verify) | — | ファイルの改ざんを確認 |
| [`fund`](inspection.md#fund) | — | 支援先 URL を表示 |
| [`login` / `adduser`](publishing.md#login) | — | ログイン・ユーザー登録 |
| [`logout` / `whoami`](publishing.md#logout) | — | ログアウト・ユーザー確認 |
| [`pack`](publishing.md#pack) | — | tarball を作成 |
| [`publish`](publishing.md#publish) | — | パッケージを公開 |
| [`dist-tag`](publishing.md#dist-tag) | `dist-tags` | タグを表示・変更 |
| [`get`](maintenance.md#get) | — | 設定を表示 |
| [`cache`](maintenance.md#cache) | — | キャッシュを表示・削除 |
| [`version`](maintenance.md#version) | — | バージョン情報を表示・更新 |
| [`rebuild`](maintenance.md#rebuild) | `rb` | ビルドスクリプトを再実行 |
| [`upgrade`](maintenance.md#upgrade) | — | tnpm を更新 |
| [`alias`](maintenance.md#alias) | — | `npm` のエイリアスを設定 |

## 注意

- `run` / `exec` / `create` は、対象の名前より後ろの引数をそのまま実行するコマンドへ渡します。tnpm のオプションは対象より前に書きます。
- `--json`、`--registry`、`--userconfig`、`--globalconfig`、`--color` などは共通で使えます。
- オプションの一覧は [CLI リファレンス](../../cli.md) を参照してください。
- 終了コードは成功 `0`、失敗 `1` です。`outdated` は更新候補があると `1` を返します。
