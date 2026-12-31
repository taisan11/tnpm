# 出力と進捗

## 結果の表示

`install` / `add` / `update` / `uninstall` は、追加・更新・削除したパッケージを表示します。

```text
+ foo@1.2.0
~ bar 1.0.0 -> 1.1.0
- baz@2.0.0

installed 1 package, updated 1 package, removed 1 package
```

変更がなければ `No package changes.`（`update` では `No packages were updated.`）と表示します。

`update --json` は次のような JSON を返します。

```json
{
  "updated": 1,
  "mode": "installed",
  "changes": [
    { "name": "app", "kind": "updated", "from": "1.0.0", "to": "1.1.0", "location": "node_modules/app" }
  ]
}
```

`mode` は `installed` / `lockfile` / `planned`、`kind` は `added` / `updated` / `removed` です。

## 進捗と警告

結果は標準出力、進捗・警告・エラーは標準エラーに表示します。進捗は端末では同じ行を更新し、ファイルやパイプに出力したときは行を追加します。`--no-progress` で非表示にできます。

JSON 出力とエラー・進捗は混ざらないため、`tnpm update --json > result.json` のように保存できます。

## 色

端末に応じて自動で色を付けます。`--no-color` または環境変数 `NO_COLOR=1` で無効にできます。

## 終了コード

成功時は `0`、エラー時は `1` です。`outdated` は更新候補があると `1`、なければ `0` を返します。`run` や `exec` などで実行したコマンドの失敗は、その終了コードを引き継ぎます。
