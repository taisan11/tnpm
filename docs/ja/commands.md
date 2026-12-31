# コマンド一覧

よく使うコマンドと動作の概要です。すべてのオプションは [CLI リファレンス](cli.md) を参照してください。

## 例

```sh
tnpm init -y                     # package.json を作成
tnpm install                     # 依存をインストール
tnpm add react                   # dependencies に追加
tnpm add react@19.0.0 -E         # バージョンを固定して追加
tnpm add typescript -D           # devDependencies に追加
tnpm add jsr:@luca/cases         # JSR パッケージを追加
tnpm ci --ignore-scripts         # lockfile どおりにクリーンインストール
tnpm uninstall react             # 依存を削除（remove / rm も同じ）
tnpm outdated                    # 更新可能な依存を表示
tnpm update                      # 宣言した範囲内で更新
tnpm update --latest             # 最新版へ更新（package.json も更新）
tnpm prune                       # 不要な依存を削除
tnpm run build -- --watch        # スクリプトを実行
tnpm exec --package=typescript -- tsc --version
tnpm create vite my-app --template react
tnpm ls --all                    # 依存を一覧表示
tnpm why react                   # 依存の経路を表示
tnpm rebuild esbuild             # インストール済み依存を再ビルド
tnpm audit                       # 脆弱性を確認
tnpm verify                      # インストール後の改ざんを確認
tnpm view react version          # レジストリの情報を表示
tnpm get registry                # 設定を表示
tnpm login                       # ログイン
tnpm pack --dry-run              # 公開内容を確認
tnpm publish --access public     # 公開
tnpm cache                       # キャッシュ使用量を表示
tnpm cache rm                    # キャッシュを削除
tnpm upgrade                     # tnpm 自体を更新
```

## パッケージのインストール

- `tnpm install`: `package.json` の依存を解決してインストールします。互換性のある `tnpm-lock.json` があれば再利用します。
- `tnpm add PACKAGE`: 依存を追加します。`-D` / `-O` / `-E` で保存先やバージョン形式を指定できます。
- `tnpm ci`: `tnpm-lock.json` どおりにクリーンインストールします。lockfile が必要で、パッケージの追加指定はできません。
- `tnpm uninstall PACKAGE`: 依存を削除します。不要になった依存も片付けます。
- `tnpm update`: 宣言したバージョン範囲内で更新します。`--latest` は範囲を越えて最新版に更新し、`package.json` も書き換えます。
- `tnpm outdated`: 更新可能な直接依存を表示します。更新がある場合は終了コード 1 を返します。
- `tnpm prune`: 不要な依存を削除します。`--all` で `node_modules` 全体を削除します。

インストールの詳細は [インストールと lockfile](install-and-lockfile.md) を参照してください。

## スクリプトとコマンドの実行

- `tnpm run [SCRIPT]`: `package.json` のスクリプトを実行します。引数なしで一覧を表示します。
- `tnpm run build -- --watch`: `--` 以降はスクリプトに渡します。`tnpm build --watch` でも同じです。
- `tnpm run ./src/main.ts`: JavaScript / TypeScript ファイルを直接実行します。
- `tnpm x COMMAND`: ローカルのコマンドを実行します。なければパッケージを取得して実行します。
- `tnpm create NAME`: `create-NAME` を取得して実行します（例: `tnpm create vite my-app`）。
- `tnpm init [PATH]`: `package.json` を作成します。通信は行いません。

スクリプトが存在しない場合、`node_modules/.bin` の同名コマンドを実行します。`--if-present` はどちらもない場合にエラーにしません。

## workspaces

```sh
tnpm install
tnpm add typescript -D -w my-package
tnpm run -w my-package build
tnpm run --workspaces --if-present test
tnpm run --workspaces --parallel build
tnpm run --workspaces --topological build
tnpm run -r --filter "my-package..." build
```

`-w` で workspace を選択し、`--workspaces` で全 workspace を対象にします。`--filter` / `-F` で名前・glob・依存関係から絞り込めます。並列実行は `--parallel` または `--concurrency N`、依存先から順に実行するには `--topological` を指定します。

詳しくは [workspaces と依存ソース](dependency-sources.md) を参照してください。

## 調査と管理

- `tnpm ls`: インストール済みの依存を表示します。`--all` で推移依存も表示し、`--depth=N` で深さを指定できます。
- `tnpm view PACKAGE [FIELD...]`: レジストリの情報を表示します。`--json` で JSON 出力、`--no-cache` で最新情報を取得します。
- `tnpm why PACKAGE`: どの依存から必要とされているか、ルートからの経路を表示します（`explain` も同じ）。
- `tnpm audit`: 脆弱性を確認します。`--audit-level` で失敗にする深刻度を指定します。
- `tnpm verify`: インストール後のファイル改ざんや共有キャッシュの破損を確認します。
- `tnpm rebuild`: インストール済み依存のビルドスクリプトを再実行します。`--trust NAME` で許可を追加できます。
- `tnpm fund`: 支援先の URL を表示します。
- `tnpm get KEY...`: 有効な設定を表示します。認証情報は表示しません。
- `tnpm cache [rm]`: キャッシュの使用量を表示、または削除します。
- `tnpm version [RELEASE]`: バージョンを表示・更新します。
- `tnpm alias create|delete`: `npm` コマンドのエイリアスを追加・削除します。
- `tnpm upgrade`: tnpm 自体を最新の安定版に更新します。

## 認証と公開

```sh
tnpm login
tnpm whoami
tnpm logout
tnpm pack --dry-run
tnpm publish
tnpm dist-tag ls @team/widget
tnpm dist-tag add @team/widget@1.2.3 next
tnpm dist-tag rm @team/widget next
```

詳しくは [認証と公開](publishing.md) を参照してください。

## グローバルインストール

```sh
tnpm install -g typescript
tnpm ls -g
tnpm update -g typescript
tnpm uninstall -g typescript
```

`-g` は install・uninstall・update・outdated・ls で使えます。管理者権限は不要です。

## 終了コード

成功時は `0` です。エラー時は `1`、`outdated` は更新候補がある場合に `1` を返します。`run` などで実行したコマンドの終了コードは引き継がれます。
