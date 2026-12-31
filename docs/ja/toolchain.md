# TypeScript ツールチェーン

tnpm は TypeScript 7.1 のプロジェクトで、`tnpm run` から実行される `tsc` を tsrs に自動で置き換えます。`package.json` のスクリプトを書き換える必要はありません。

```json
{
  "scripts": {
    "check": "tsc --noEmit",
    "build": "tsc -p tsconfig.build.json"
  }
}
```

## 設定

`.npmrc` で動作を変更できます。

```ini
toolchain-tsrs=auto
```

| 値 | 動作 |
| --- | --- |
| `auto`（既定） | プロジェクトの `typescript` が 7.1.x のときだけ置き換える |
| `on` | TypeScript のバージョンに関係なく置き換える |
| `off` | 置き換えない |

環境変数 `npm_config_toolchain_tsrs` でも指定できます。設定は `.npmrc` より環境変数、環境変数より CLI が優先されます。

## 注意点

- 型検査ではなく実行だけを置き換えるのではなく、`tsc` のコマンド自体を tsrs に置き換えます。`--noEmit` や通常のビルド、watch モードを使えます。
- `--init` と `--showConfig` には対応していないため、元の `tsc` があればそちらを使います。
- `node node_modules/typescript/bin/tsc` のようにパスを直接指定した場合は置き換えられません。
- 対象は `tnpm run` で実行したスクリプトと、その前後のフックです。`tnpm exec tsc`、依存インストール時のスクリプト、`import "typescript"` は対象外です。
- TypeScript のバージョンと tsrs の対応バージョンは完全には一致しません。型エラーや出力に違いがないか確認してから使ってください。問題がある場合は `toolchain-tsrs=off` にしてください。
- オフラインでも使えます。初回実行時に展開のための準備をします。
