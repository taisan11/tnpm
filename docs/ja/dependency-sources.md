# workspaces と依存ソース

## workspaces

ルートの `package.json` に `workspaces` を書くか、`pnpm-workspace.yaml` / `tnpm-workspace.yaml` に `packages` を書くと、複数パッケージを 1 つのプロジェクトとして管理できます。

```json
{
  "private": true,
  "workspaces": ["packages/*"]
}
```

```yaml
# pnpm-workspace.yaml
packages:
  - "packages/*"
```

```sh
tnpm install
tnpm add typescript -D -w my-package
tnpm uninstall typescript -w my-package
tnpm run -w my-package build
tnpm run --workspaces --if-present test
tnpm run --workspaces --parallel build
tnpm run --workspaces --topological --concurrency 4 build
tnpm run -r --filter "...my-package" build
tnpm run -r --filter "my-package..." --filter "!docs" build
```

- `-w NAME` / `--workspace NAME`: workspace を選択します。名前、相対ディレクトリ、親ディレクトリで指定できます。
- `--workspaces` / `-r`: すべての workspace を選択します。
- `--filter` / `-F`: 名前・glob・パスで絞り込みます。`pkg...` はそのパッケージと依存先、`...pkg` は依存元、`!` は除外です。
- `--parallel` / `--concurrency N`: 選択した workspace を並列実行します。
- `--topological`: 依存先の workspace から順に実行します。

ワークスペース全体で 1 つの `tnpm-lock.json` を使います。workspace 間の依存は通常のバージョン範囲か `workspace:*` / `workspace:^` / `workspace:~` で指定できます。`workspace:` を含む manifest は、そのままでは公開できないため公開前に書き換えてください。

## ローカル依存

```sh
tnpm add ./packages/helper
tnpm add ./helper.tgz
tnpm add 'helper@file:../helper'
```

`file:` で指定したディレクトリはコピーしてインストールされます。`.git` や `node_modules` は含まれません。再インストールすると最新の内容に更新されます。シンボリックリンクを含むディレクトリはインストールできません。

ローカルの tarball も `file:` で指定できます。

## URL の tarball

```sh
tnpm add https://example.com/helper-1.0.0.tgz
tnpm add 'helper@https://example.com/helper.tgz'
```

HTTP(S) の tarball を直接依存として追加できます。認証が必要な場合は `.npmrc` に URL スコープの認証を設定してください。URL の一部にユーザー名やパスワードを含めることはできません。

## Git 依存

```json
{
  "dependencies": {
    "helper": "git+https://example.com/team/helper.git#v1.0.0",
    "another": "github:team/another#semver:^2.0.0"
  }
}
```

Git の URL、`github:` / `gitlab:` / `bitbucket:`、GitHub の `owner/repo` 形式に対応しています。`#` の後にコミット、タグ、ブランチ、`semver:` の範囲を指定できます。

Git コマンドが PATH 上に必要です。submodule とリポジトリ内の `file:` 依存には対応していません。認証には SSH または Git の credential helper を使ってください。パスワードを含む URL は使えません。

## overrides

ルートの `package.json` の `overrides` で、推移依存のバージョンを強制できます。

```json
{
  "dependencies": { "shared": "^2.0.0", "parent": "^1.0.0" },
  "overrides": {
    "shared": "$shared",
    "parent@^1": {
      ".": "^1.0.0",
      "child": "^3.0.0"
    }
  }
}
```

- 単純な指定: `"package": "^2.0.0"`
- バージョン条件付き: `"parent@^1": { "child": "^3.0.0" }`
- 自身の差し替え: `"."`
- 直接依存の指定を参照: `"$name"`

overrides はルートの `package.json` だけに書けます。変更したら `tnpm install` で lockfile を更新してください。

## npm: エイリアス

```json
{
  "dependencies": {
    "my-util": "npm:real-util@^2"
  }
}
```

`alias@npm:real-package@range` の形式で、別の名前でパッケージをインストールできます。`tnpm add 'my-util@npm:real-util@^2'` でも追加できます。入れ子の `npm:` は使えません。

## engines とネイティブビルド

- `engines.node` / `engines.bun` / `engines.tnpm` が現在の環境と合わない場合は警告を出します。`--engine-strict` でエラーにできます。
- `os` / `cpu` / `libc` が合わない依存はインストールできません。`optionalDependencies` の場合はスキップされます。
- `binding.gyp` があり、`install` / `preinstall` スクリプトがないパッケージは `node-gyp rebuild` を実行します。Node.js、Python、C/C++ コンパイラーは別途必要です。

ネイティブビルドなど、依存パッケージのビルドスクリプトを許可するには `trustedDependencies` に追加します。詳しくは [セキュリティと診断](security-and-diagnostics.md) を参照してください。
