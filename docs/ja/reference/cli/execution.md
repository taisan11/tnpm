# スクリプトと実行

## `run` {#run}

```sh
tnpm run
tnpm run build
tnpm run build -- --watch
tnpm run --if-present test
tnpm run ./src/main.ts -- --port 3000
tnpm build
```

- 引数なしでスクリプト一覧を表示します（`--json` にも対応）。
- `pre<SCRIPT>` と `post<SCRIPT>` も実行します。`--ignore-scripts` は前後のフックだけを止めます。
- 指定したスクリプトがない場合は、`node_modules/.bin` の同名コマンドを実行します。
- それもなければ `.js` / `.jsx` / `.mjs` / `.cjs` / `.ts` / `.tsx` / `.mts` / `.cts` のファイルとして直接実行します。
- `--if-present` は一致するものがなくても成功します。
- スクリプト名より後の引数は、tnpm のオプションではなく実行するスクリプトに渡されます。

## workspaces の `run`

```sh
tnpm run -w app build
tnpm run --workspaces --if-present test
tnpm run --workspaces --parallel build
tnpm run --workspaces --topological --concurrency 4 build
```

| オプション | 説明 |
| --- | --- |
| `-w NAME` / `--workspace NAME` | workspace を選択 |
| `--workspaces` | すべての workspace を選択 |
| `--filter` / `-F SELECTOR` | 名前・glob・依存関係で絞り込む |
| `--parallel` | 並列実行する |
| `--concurrency N` | 並列数を指定して並列実行する |
| `--topological` | 依存先の workspace から順に実行する |

## `exec` / `x` {#exec}

```sh
tnpm x tsc --version
tnpm exec --package=typescript -- tsc --version
tnpm exec --package=eslint --package=prettier --call "eslint ."
```

まずプロジェクトの `node_modules/.bin` にあるコマンドを実行します。なければ `~/.tnpm/exec/` にパッケージを取得して実行します。`--package` / `-p` でパッケージを指定し、`--call` / `-c` でコマンドを指定できます。`--no-cache` で取得し直せます。

## `create`

```sh
tnpm create vite my-app --template react
tnpm create vite@latest my-app
```

`create NAME` は `create-NAME` パッケージを取得して実行します。`NAME` は必須です。`NAME` より後の引数はそのままパッケージに渡されます。

## `init`

```sh
tnpm init -y
tnpm init my-app
tnpm init examples/my-app
```

指定したディレクトリに `package.json` を作成します。既存のファイルがある場合は、足りない項目だけを追加します。ネットワークには接続しません。

## 関連ページ

- [ランナー](../../runner.md)
- [出力と進捗](../../cli-output.md)
