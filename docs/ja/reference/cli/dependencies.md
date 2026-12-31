# 依存関係の操作

依存の書き方は [package.json](../package-json.md)、配置の仕組みは [インストールと lockfile](../../install-and-lockfile.md) を参照してください。

## `install` / `i` / `add` {#install}

```sh
tnpm install
tnpm add react
tnpm add typescript -D
tnpm add react@19.0.0 -E
tnpm add jsr:@luca/cases
tnpm install --node-linker=hoisted
```

| オプション | 説明 |
| --- | --- |
| `-D` / `--save-dev` | `devDependencies` に追加 |
| `-O` / `--save-optional` | `optionalDependencies` に追加 |
| `-P` / `--save-prod` | `dependencies` に追加 |
| `-E` / `--save-exact` | バージョンを固定して保存 |
| `--no-save` | `package.json` と lockfile を変更しない |
| `--package-lock-only` | `tnpm-lock.json` だけを更新する |
| `--omit=dev,optional,peer` | 指定した種類を配置しない |
| `--production` | dev 依存を配置しない |
| `--ignore-scripts` | スクリプトを実行しない |
| `--offline` | キャッシュだけを使う |
| `--no-cache` | キャッシュを使わない |
| `--node-linker=isolated\|hoisted` | 配置方式を指定 |
| `--trust NAME` | 依存スクリプトの許可を追加 |
| `-w NAME` / `--workspace NAME` | 対象の workspace を指定 |

## `ci`

```sh
tnpm ci
tnpm ci --ignore-scripts
tnpm ci --omit=dev
```

`tnpm-lock.json` どおりにクリーンインストールします。`package.json` と lockfile が一致しない場合は、`node_modules` を変更する前に失敗します。lockfile は必要で、パッケージ名や `--package-lock-only` は指定できません。

## `uninstall` / `remove` / `rm` {#uninstall}

```sh
tnpm uninstall react
tnpm rm eslint -w web
```

依存の宣言を削除し、不要になった依存も片付けます。`-w` で workspace を選択できます。

## `update` {#update}

```sh
tnpm update
tnpm update react
tnpm update --latest
tnpm update astro --latest --save-exact
```

- 通常の `update` は、`package.json` に書かれたバージョン範囲内で更新します。
- `--latest` は範囲を越えて最新版に更新し、`package.json` のバージョンも書き換えます。
- 指定したパッケージだけを更新することもできます。

更新後にアプリケーションが動くかはテストしてください。

## `outdated`

```sh
tnpm outdated
tnpm outdated react --json
tnpm outdated --plain
```

直接依存の現在のバージョン、範囲内の最新版（wanted）、最新版（latest）を表示します。更新できる依存がある場合は終了コード 1 を返します。`file:` や Git、workspace などのレジストリ以外の依存は表示しません。

## `prune`

```sh
tnpm prune
tnpm prune --omit=dev
tnpm prune --all
```

不要になった依存を `node_modules` から削除します。`--all` は `node_modules` 全体を削除します。`package.json`、lockfile、キャッシュは削除しません。

## グローバル

```sh
tnpm install -g typescript
tnpm ls -g
tnpm update -g typescript
tnpm uninstall -g typescript
tnpm outdated -g
```

global では install / uninstall / update / outdated / ls が使えます。workspace 指定とは併用できません。
