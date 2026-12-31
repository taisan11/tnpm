# .npmrc の設定

tnpm は npm と同じ形式の `.npmrc` を読み込みます。プロジェクトの設定はプロジェクトルートの `.npmrc`、ユーザー共通の設定は `~/.npmrc` に書きます。

## 優先順位

設定は後のものほど優先されます。

1. tnpm の既定値
2. global npmrc（通常は `<prefix>/etc/npmrc`）
3. user npmrc（通常は `~/.npmrc`）
4. プロジェクトルートの `.npmrc`
5. `npm_config_*` 環境変数
6. コマンドラインオプション

設定ファイルの場所は `--userconfig` / `--globalconfig` で変更できます。

## 書き方

```ini
# コメント
registry=https://registry.npmjs.org/
node-linker=isolated
minimum-release-age=720
omit[]=dev
omit[]=optional
store-dir="~/tnpm-store"
```

- `key=value` の形式で書きます。値を省略したキーは `true` になります。
- `#` と `;` がコメントです。
- `key[]=value` を繰り返すと配列になります。
- `${NAME}` で環境変数を展開します。未定義でもエラーにはならず、そのまま残ります。`${NAME?}` は未定義なら空になります。
- パスの設定では `~/` をホームディレクトリに展開します。
- 環境変数は `npm_config_node_linker` のように書けます（アンダースコアはハイフンとして扱われます）。

## よく使う設定

| 設定 | 既定値 | 説明 |
| --- | --- | --- |
| `registry` | `https://registry.npmjs.org/` | パッケージの取得先 |
| `@scope:registry` | なし | スコープごとの取得先 |
| `@jsr:registry` | `https://npm.jsr.io/` | JSR パッケージの取得先 |
| `node-linker` | `isolated` | `isolated` または `hoisted` |
| `store-dir` | `~/.tnpm/cache` | 共有ストアとキャッシュの場所（絶対パス） |
| `minimum-release-age` | `720` | 新しいバージョンを使い始めるまでの分数（0 で無効） |
| `ignore-scripts` | `false` | スクリプトを実行しない |
| `omit` | なし | `dev` / `optional` / `peer` を配置しない |
| `audit-level` | `info` | `audit` が失敗する深刻度 |
| `toolchain-tsrs` | `auto` | `tsc` を tsrs に置き換える条件 |

その他の設定は [.npmrc リファレンス](reference/npmrc.md) を参照してください。

## 認証

認証情報は取得先の URL に合わせて設定します。

```ini
@team:registry=https://registry.example.com/npm/
//registry.example.com/npm/:_authToken=${NPM_TOKEN}
```

トークンをリポジトリに書かないでください。環境変数を使うのがおすすめです。

認証には次の形式を使えます。

- `//host/path/:_authToken`: Bearer トークン
- `//host/path/:_auth`: base64 の Basic 認証
- `//host/path/:username` と `:_password`: ユーザー名と base64 のパスワード
- `//host/path/:certfile` と `:keyfile`: クライアント証明書
- `cafile`: CA 証明書

スコープのない `_authToken` などはエラーになります。`tnpm get` は認証情報を表示しません。

## 設定を確認する

```sh
tnpm get registry
tnpm get node-linker store-dir
tnpm get --json
```

`tnpm get` は `package.json` ではなく、有効になっている npm 設定を表示します。

`npm config set` / `npm config edit` はありません。`.npmrc` を直接編集してください。
