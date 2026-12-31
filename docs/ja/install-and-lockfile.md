# インストールと lockfile

## lockfile

tnpm は `tnpm-lock.json` にインストール結果を保存します。npm の `package-lock.json` は読み書きしません。

- `tnpm install`: `package.json` に合わせて依存をインストールし、`tnpm-lock.json` を更新します。互換性のある lockfile があればその内容を再利用します。
- `tnpm ci`: `tnpm-lock.json` どおりにクリーンインストールします。`package.json` と lockfile が一致しない場合はエラーになり、`node_modules` は変更しません。
- `--package-lock-only`: `node_modules` を変更せず、`tnpm-lock.json` だけを更新します。
- `--no-save`: `package.json` と lockfile を保存しません。

`package.json` と `tnpm-lock.json` は一緒にバージョン管理してください。

## 配置方式

既定は `node-linker=isolated` です。プロジェクトの直接依存と、各パッケージが宣言した依存だけがリンクされるため、宣言していないパッケージは import できません。依存ファイルは共有ストアとハードリンクで共有されます。

従来の npm に近い配置にしたい場合は `hoisted` を使います。

```sh
tnpm install --node-linker=hoisted
```

または `.npmrc` に設定します。

```ini
node-linker=hoisted
```

共有ストアの場所は既定で `~/.tnpm/cache` です。変更する場合は絶対パスで指定します。

```ini
store-dir=/path/to/tnpm-store
```

::: warning 共有ファイルの編集
isolated 配置では、`node_modules` 内のファイルと共有ストアが同じ実体です。依存ファイルを直接編集すると、他のプロジェクトのインストールにも影響することがあります。パッチを当てる場合は `pnpm patch` のような専用の仕組みか、依存をローカルにコピーする方法を検討してください。
:::

## インストールの高速化

同じパッケージは展開済みの内容を再利用します。2 回目以降のインストールでは、変更のないパッケージを再展開しません。`ci` でもキャッシュを利用します。

- 新しいバージョンの取得を避けたい場合は `tnpm install --offline` を使います。必要なデータがキャッシュになければエラーになります。
- キャッシュを使わずに取得したい場合は `--no-cache` を使います。`--offline` とは同時に指定できません。
- キャッシュの使用量は `tnpm cache`、削除は `tnpm cache rm` で行えます。

## 開発用・任意依存の省略

```sh
tnpm install --omit=dev
tnpm install --omit=optional
tnpm install --omit=dev,optional,peer
tnpm install --production
tnpm ci --omit=dev
```

`--omit` は指定した種類の依存を `node_modules` に配置しません。lockfile からは削除しません。

## プラットフォームとエンジン

`os` / `cpu` / `libc` が現在の環境と合わない依存は、必須ならインストールを中止し、`optionalDependencies` ならスキップします。`engines` が合わない場合は警告を出します。`--engine-strict` を指定するとエラーになります。

## グローバルインストール

```sh
tnpm install -g typescript
tnpm update -g typescript
tnpm uninstall -g typescript
tnpm ls -g
```

既定のインストール先は Unix で `~/.local`、Windows で `%LOCALAPPDATA%\Programs\tnpm` です。管理者権限は不要です。`prefix` 設定で変更できます。

## インストール後に確認する

```sh
tnpm verify
tnpm audit
```

`verify` はインストール後のファイルが変わっていないかを確認します。`audit` は依存の脆弱性を確認します。
