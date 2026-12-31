# セキュリティと診断

## 依存スクリプトの許可

依存パッケージのインストールスクリプト（`preinstall` / `install` / `postinstall`、ソース依存の `prepare`、暗黙の `node-gyp` ビルド）は、既定では信頼したものだけ実行します。

許可するには次のいずれかを使います。

- ルートの `package.json` に `trustedDependencies` を追加する
- コマンドに `--trust NAME` を付ける

```json
{
  "dependencies": { "my-native": "^1.0.0" },
  "trustedDependencies": ["my-native"]
}
```

```sh
tnpm install --trust my-native
tnpm rebuild my-native --trust my-native
```

esbuild や sharp など、よく使われるパッケージの一部は最初から許可されています。`--trust` はその実行だけで有効で、`package.json` は変更しません。すべての依存スクリプトを止めたい場合は `--ignore-scripts` を指定します。

許可は「名前による許可」であり、パッケージの安全性を保証するものではありません。信頼できるパッケージだけを追加してください。

## ビルドのサンドボックス

許可した依存スクリプトをサンドボックス内で実行できます。

```sh
tnpm install --build-sandbox
```

`.npmrc` に `build-sandbox=true` と書くと常に有効になります。

- macOS / Linux では、書き込み先をパッケージと一時ディレクトリに制限し、ネットワーク接続も制限します。
- Windows では環境変数の一部を隠すだけで、ファイルやネットワークは制限されません。
- ルートや workspace 自身のスクリプトは対象外です。

すべてのビルドがサンドボックス内で動くとは限らないため、信頼できないパッケージを入れないことが基本です。

## 新しいリリースを待つ

公開直後のバージョンを誤って入れるのを防ぐため、既定では公開から 12 時間（720 分）未満のバージョンを使いません。

```ini
# .npmrc
minimum-release-age=720
```

`0` にすると無効になります。コマンドラインでは `--minimum-release-age=0` のように指定できます。条件を満たすバージョンがない場合はインストールが失敗します。

## マルウェアの確認

インストール時に、レジストリのパッケージを既知のマルウェア情報と照合します。問題が見つかるとインストールを中止します。

```ini
# .npmrc
advisory-check=on
```

- `on`（既定）: 確認できない場合は警告して続行
- `required`: 確認できない場合もエラー
- `off`: 無効

Bun 互換のセキュリティスキャナーも使えます。

```ini
security-scanner=my-scanner
```

セキュリティスキャナーは事前にプロジェクトへインストールしてください。

## インストール後の確認

```sh
tnpm verify
tnpm verify --json
```

`tnpm verify` は、インストール後にパッケージのファイルが変更されていないか、共有キャッシュが壊れていないかを確認します。問題があれば終了コード 1 で終了します。

## 依存の調査

```sh
tnpm why react
tnpm why 'react@^19' --json
tnpm why node_modules/parent/node_modules/react
```

`tnpm why` は、パッケージがなぜインストールされているのか、どの依存から必要とされているかを `tnpm-lock.json` から表示します。インストール済みのファイルを調べるコマンドではありません。

## 脆弱性の監査

```sh
tnpm audit
tnpm audit --audit-level=high
tnpm audit --omit=dev
tnpm audit --json
```

lockfile にあるレジストリのパッケージを脆弱性データベースに照会します。`node_modules` は不要です。`--audit-level` は、指定した深刻度以上の問題があれば終了コード 1 にする設定です（`info` / `low` / `moderate` / `high` / `critical` / `none`）。自動修正は行いません。

ローカル・Git・URL の tarball・workspace 自体は照会対象から外れます。

## rebuild

```sh
tnpm rebuild
tnpm rebuild esbuild
tnpm rebuild 'my-native@^1' --trust my-native
```

インストール済みの依存のビルドスクリプトを再実行します。`package.json` と lockfile は変更せず、パッケージの取得も行いません。`--ignore-scripts` を付けるとコマンドのリンクだけを作り直します。

## 関連ページ

- [インストールと lockfile](install-and-lockfile.md)
- [package.json](reference/package-json.md)
- [.npmrc](reference/npmrc.md)
