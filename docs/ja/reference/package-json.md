# package.json

tnpm が利用する主なフィールドです。ここに書かれていないフィールドも保持されますが、npm のすべての機能が使えるわけではありません。

## 基本

| フィールド | 説明 |
| --- | --- |
| `name` | パッケージ名。公開時は必須 |
| `version` | バージョン。公開・`version` コマンド・workspace で使用 |
| `private` | `true` の場合は公開できない |
| `description` / `license` | `init` で初期値を作成。公開情報にも使う |
| `main` | `init` で初期値を作成。パッケージング時に含める |
| `bin` | 実行するコマンド。`node_modules/.bin` にリンクされる |
| `funding` | `tnpm fund` で表示する支援先 URL |
| `scripts` | スクリプト。`tnpm run` や lifecycle で使用 |
| `files` | `pack` / `publish` に含めるファイル |

## 依存関係

```json
{
  "name": "example",
  "version": "1.0.0",
  "dependencies": {
    "react": "^19.0.0",
    "util-alias": "npm:real-util@^2",
    "@luca/cases": "jsr:@luca/cases@^1"
  },
  "devDependencies": {
    "typescript": "^5.0.0"
  },
  "optionalDependencies": {},
  "peerDependencies": {
    "react-dom": "^19.0.0"
  },
  "peerDependenciesMeta": {
    "react-dom": { "optional": true }
  }
}
```

- `dependencies`: 通常の依存
- `devDependencies`: 開発用の依存。`--omit=dev` や `--production` でインストールを省略できる
- `optionalDependencies`: 環境に合わない場合に省略できる依存
- `peerDependencies`: 一緒に使う必要がある依存。既定で自動解決される
- `peerDependenciesMeta`: peer を任意にする場合は `"optional": true`

バージョンは `^1.2.3`、`~1.2.3`、`1.2.3`、`>=1`、`*`、`latest` などが書けます。`npm:` エイリアス、`jsr:`、`file:`、Git、HTTP(S) の tarball、`workspace:` にも対応しています。詳しくは [workspaces と依存ソース](../dependency-sources.md) を参照してください。

## workspaces と overrides

```json
{
  "private": true,
  "workspaces": ["packages/*"],
  "overrides": {
    "some-dependency": "^2.0.0",
    "parent@^1": { "child": "^3.0.0" }
  },
  "trustedDependencies": ["my-native-addon"]
}
```

- `workspaces`: workspace のディレクトリ。`pnpm-workspace.yaml` / `tnpm-workspace.yaml` でも指定できる
- `overrides`: 推移依存のバージョンを強制する。ルートの `package.json` のみ
- `trustedDependencies`: インストールスクリプトの実行を許可する依存名。ルートのみ

`workspaces` や `overrides` を含むファイルを変更したら、`tnpm install` で lockfile を更新してください。

## engines とプラットフォーム

| フィールド | 説明 |
| --- | --- |
| `engines.node` / `engines.bun` / `engines.tnpm` | 必要なバージョン。合わない場合は警告（`--engine-strict` でエラー） |
| `engines.bun` のみ指定 | 実行エンジンが Bun になる |
| `os` / `cpu` / `libc` | 対応する OS / CPU / libc |
| `binding.gyp` | `install` / `preinstall` がなければ `node-gyp rebuild` を実行 |

`engines.npm` は使用しません。ネイティブビルドには Node.js、Python、C/C++ コンパイラーが必要です。

## 公開

```json
{
  "name": "@team/widget",
  "version": "1.2.3",
  "files": ["dist/**", "README.md"],
  "publishConfig": {
    "registry": "https://registry.example.com/",
    "tag": "next",
    "access": "public"
  }
}
```

`publishConfig` で使えるのは `registry` / `tag` / `access` だけです。詳しくは [認証と公開](../publishing.md) を参照してください。

## スクリプト

```json
{
  "scripts": {
    "dev": "vite --host",
    "build": "tsc && vite build",
    "prebuild": "echo preparing",
    "postbuild": "echo completed"
  }
}
```

`tnpm run build` では `prebuild` → `build` → `postbuild` の順に実行します。依存パッケージのインストールスクリプトは既定で許可制です。詳しくは [スクリプトと実行](cli/execution.md) と [セキュリティと診断](../security-and-diagnostics.md) を参照してください。
