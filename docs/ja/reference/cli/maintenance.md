# 管理と保守

## `get` {#get}

```sh
tnpm get registry
tnpm get node-linker store-dir
tnpm get --json
```

有効な npm 設定を表示します。`package.json` を取得するコマンドではありません。認証トークンやパスワードなどは表示されません。詳しくは [.npmrc](../npmrc.md) を参照してください。

## `cache` {#cache}

```sh
tnpm cache
tnpm cache --json
tnpm cache rm
```

キャッシュの使用量を表示します。`cache rm` は tnpm のキャッシュを削除します。npm のキャッシュやプロジェクトの `node_modules`、`tnpm-lock.json` は削除しません。

::: warning
`store-dir` を変更している場合、そのディレクトリは `cache rm` の対象になりません。また、キャッシュ削除中に他の tnpm コマンドを実行しないでください。
:::

## `upgrade` {#upgrade}

```sh
tnpm upgrade
tnpm upgrade --json
```

tnpm 自体を最新の安定版に更新します。インストール先への書き込み権限が必要です。引数は指定できません。

## `alias` {#alias}

```sh
tnpm alias create
tnpm alias delete
```

`npm` コマンドを `tnpm` で使えるようにします。Unix では bash / zsh / fish の設定ファイルにエイリアスを追加します。Windows では `npm.cmd` / `npm.ps1` を作成します。元の npm は変更しません。変更後は新しいターミナルを開いてください。

## `version` {#version}

```sh
tnpm version
tnpm version patch
tnpm version prerelease --preid=beta
tnpm version minor --no-git-tag-version
```

バージョン情報を表示するか、`package.json` と `tnpm-lock.json` のバージョンを更新します。`major` / `minor` / `patch` / `premajor` / `preminor` / `prepatch` / `prerelease` / `from-git` / 明示的なバージョンを指定できます。Git リポジトリでは、作業ツリーがクリーンな場合にコミットとタグを作成します。`--no-git-tag-version` で無効にできます。

## `rebuild` {#rebuild}

```sh
tnpm rebuild
tnpm rebuild esbuild
tnpm rebuild my-native --trust my-native
```

インストール済みの依存のビルドスクリプトやコマンドのリンクを再実行します。`package.json` と lockfile は変更せず、ネットワークにも接続しません。`--ignore-scripts` ではコマンドのリンクだけを作り直します。

## 関連ページ

各コマンドの全オプションは [CLI リファレンス](../../cli.md) を参照してください。
