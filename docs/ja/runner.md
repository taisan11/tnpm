# ランナー

`tnpm run` は `package.json` のスクリプトと、JavaScript / TypeScript のファイルを直接実行できます。ファイル名と同じスクリプトがある場合は、スクリプトが優先されます。

```sh
tnpm run build -- --watch
tnpm run ./src/main.ts -- --port 3000
tnpm run ./src/main.js
tnpm run --engine=bun ./src/main.ts
```

## エンジンの選択

既定では Node.js を使います。次の優先順位でエンジンを選びます。

1. `--engine=node` または `--engine=bun`
2. `.npmrc` の `engine=node` / `engine=bun`
3. `package.json` の `engines`（`bun` だけを指定した場合は Bun）

`tnpm run --engine=bun ./main.ts` のように、エンジンの指定はスクリプト名やファイル名より前に書きます。

- Bun を使うには PATH 上に `bun` が必要です。
- Bun でファイルを実行するときは Bun 自身の変換とモジュール解決を使います。依存の自動インストールは行いません。
- スクリプトや lifecycle フックでは、PATH 上の `node` が Bun に置き換わります。絶対パスで指定した実行ファイルや、tnpm の外から実行したコマンドは変わりません。

## ファイルの直接実行

- `.js` / `.jsx` / `.mjs` / `.cjs` / `.ts` / `.tsx` / `.mts` / `.cts` を実行できます。
- Node.js を使う場合は Node 22.15 以降（Node 23 を使う場合は 23.5 以降）が必要です。
- TypeScript は変換して実行します。型検査は行わないため、必要なら `tsc --noEmit` などを別途実行してください。
- `tsconfig.json` の `paths` などの一部の設定を利用できますが、すべてのコンパイラオプションやソースマップに対応しているわけではありません。
- ファイルへの引数はシェルを通さずにそのまま渡します。
- ファイルを直接実行するときは `pre` / `post` スクリプトは実行されません。
- `tnpm run ./main.ts` のように、ファイルのパスまたはファイル名を指定します。

## import の解決

直接実行では次の import を使えます。

- `jsr:@scope/package@range` / `jsr:@scope/package@range/subpath`
- `npm:package@range` / `npm:package@range/subpath`
- `https://example.com/module.ts`
- プロジェクトの `node_modules` にあるパッケージ

詳しくは [JSR と URL import](jsr-and-url-imports.md) を参照してください。

キャッシュだけを使う場合は `--offline`、取得し直す場合は `--no-cache` を指定します。

::: warning
リモートのコードは通常のユーザー権限で実行されます。サンドボックスではありません。
:::

## パッケージスクリプト

```json
{
  "scripts": {
    "build": "vite build",
    "prebuild": "echo preparing",
    "postbuild": "echo done"
  }
}
```

`tnpm run build` では `prebuild` → `build` → `postbuild` の順に実行します。`--ignore-scripts` は前後のフックだけを止め、指定したスクリプトは実行します。

- 引数は本体のスクリプトに渡され、フックには渡されません。
- `--if-present` はスクリプトが存在しない場合にエラーにしません（ローカル bin やファイルも見つからない場合）。
- `node_modules/.bin` が PATH に追加されます。
- スクリプト内では `npm_package_name` / `npm_package_version` / `npm_lifecycle_event` などの環境変数が利用できます。
- スクリプトはシェルでそのまま実行されます。tnpm のランナーは `node ...` を実行するスクリプトには適用されません。
