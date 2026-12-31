# .npmrc リファレンス

tnpm が読み込む主な設定項目です。書き方は [.npmrc](../npmrc.md) を参照してください。

## 設定の優先順位

既定値 → global npmrc → user npmrc → プロジェクトの `.npmrc` → `npm_config_*` 環境変数 → コマンドラインオプションの順に、後のものが優先されます。

## 主な設定

| 設定 | 既定値 | 説明 |
| --- | --- | --- |
| `registry` | `https://registry.npmjs.org/` | パッケージの取得先 |
| `@scope:registry` | なし | スコープごとの取得先 |
| `@jsr:registry` | `https://npm.jsr.io/` | JSR の取得先（`--registry` では変わらない） |
| `node-linker` | `isolated` | `isolated` または `hoisted` |
| `package-import-method` | `auto` | hoisted 配置での取り込み方法: `auto` / `hardlink` / `copy` / `clone-or-copy` |
| `store-dir` | `~/.tnpm/cache` | 共有ストアとキャッシュの場所（絶対パス） |
| `minimum-release-age` | `720` | 新しいバージョンを使い始めるまでの分数。0 で無効 |
| `advisory-check` | `on` | 既知マルウェアの確認: `on` / `off` / `required` |
| `advisory-url` | OSV の URL | マルウェア情報の取得先 |
| `security-scanner` | なし | 使用するセキュリティスキャナー |
| `build-sandbox` | `false` | 依存ビルドをサンドボックスで実行する |
| `ignore-scripts` | `false` | スクリプトを実行しない |
| `engine` | なし | 実行エンジン: `node` または `bun` |
| `engine-strict` | `false` | `engines` の不一致をエラーにする |
| `legacy-peer-deps` | `false` | peer を自動解決しない |
| `strict-peer-deps` | `false` | peer のバージョン不一致をエラーにする |
| `omit` / `omit[]` | なし | `dev` / `optional` / `peer` を配置しない |
| `production` | `false` | dev 依存を配置しない |
| `audit-level` | `info` | `audit` が失敗する深刻度 |
| `tag` | `latest` | 既定の dist-tag |
| `auth-type` | `web` | `login` の方式: `web` または `legacy` |
| `otp` | なし | 公開時のワンタイムパスワード |
| `git-tag-version` | `true` | `version` で Git のコミットとタグを作る |
| `tag-version-prefix` | `v` | `version` のタグの接頭辞 |
| `allow-same-version` | `false` | 同じバージョンへの更新を許可する |
| `preid` | 空 | prerelease の識別子 |
| `toolchain-tsrs` | `auto` | `tsc` を tsrs に置き換える条件: `auto` / `on` / `off` |
| `prefix` | `/usr/local`（`-g` は `~/.local` など） | グローバルインストール先 |
| `cache` | `~/.npm` | npm 互換の設定。tnpm のキャッシュ先は `store-dir` |

## 認証

認証は取得先の URL に合わせて設定します。

```ini
@team:registry=https://registry.example.com/npm/
//registry.example.com/npm/:_authToken=${NPM_TOKEN}
```

| 設定 | 内容 |
| --- | --- |
| `//host/path/:_authToken` | Bearer トークン |
| `//host/path/:_auth` | base64 の Basic 認証 |
| `//host/path/:username` と `:_password` | ユーザー名と base64 のパスワード |
| `//host/path/:certfile` / `:keyfile` | クライアント証明書 |
| `cafile` | CA 証明書 |

認証情報を保存する場所は [認証と公開](../publishing.md) を参照してください。

## その他

- パスの設定では `~/` を展開します。
- `${ENV}` で環境変数を展開します。未定義ならそのまま残ります。`${ENV?}` は空になります。
- `key[]=value` の繰り返しは配列になります。
- 認証に関わるキーは `tnpm get` に表示されません。
- ここにない設定も `tnpm get` で表示できますが、動作に影響しないものもあります。
