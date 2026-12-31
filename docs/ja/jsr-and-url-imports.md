# JSR と URL import

## JSR パッケージ

```sh
tnpm add jsr:@luca/cases
tnpm add 'jsr:@luca/cases@^1'
tnpm view jsr:@luca/cases version
```

JSR のパッケージを `jsr:@scope/package@range` の形式で追加できます。公式の npm 互換配布物を使うため、通常のパッケージと同じようにインストール・更新・削除できます。

```json
{
  "dependencies": {
    "@luca/cases": "jsr:@luca/cases@^1.0.0"
  }
}
```

JSR には既定で `https://npm.jsr.io/` を使います。`--registry` を指定しても JSR の取得先は変わりません。変更したい場合は `.npmrc` に `@jsr:registry` を設定してください。

インストール時に export のサブパスは指定できません。インストール後は通常どおり `import ... from '@luca/cases'` や公開されたサブパスで使えます。

## インストールせずに import する

直接実行 (`tnpm run ./main.ts`) では、JSR・npm・HTTP(S) の import をそのまま書けます。

```ts
import { camelCase } from 'jsr:@luca/cases@1';
import { something } from 'jsr:@scope/package@^1/feature';
import value from 'npm:some-package@1';

console.log(camelCase('hello world'));
```

```sh
tnpm run ./main.ts
tnpm run --offline ./main.ts
tnpm run --no-cache ./main.ts
```

- プロジェクトに条件の合うパッケージが入っていればそれを使います。
- なければ実行用のキャッシュ（`~/.tnpm/exec/`）に取得します。プロジェクトの `package.json` や `node_modules` は変更しません。
- 自動取得したパッケージのインストールスクリプトは実行しません。ビルドが必要なパッケージは `tnpm add` してから使ってください。
- `--offline` はキャッシュだけを使います。`--no-cache` は取得し直します。

## HTTP(S) の import

```ts
import { value } from 'https://example.com/lib/value.ts';
const { extra } = await import('https://example.com/lib/extra.js');
```

HTTP(S) で配信された JavaScript / TypeScript のモジュールを直接 import できます。相対 import や動的 import、TypeScript の変換にも対応しています。

- JavaScript / TypeScript / JSON に対応しています。HTML や未対応の形式は読み込めません。
- JSON を import するときは `with { type: 'json' }` を付けます。
- URL のモジュールからパッケージを使うときは `npm:` または `jsr:` を指定してください。
- HTTP(S) の CommonJS には対応していません。ESM として扱います。
- 認証は `.npmrc` の URL スコープ設定を使います。URL にユーザー名やパスワードは書けません。
- HTTPS のページから HTTP への読み込みはできません。

URL の内容はキャッシュされます。最新の内容を使いたい場合は `--no-cache` を、ネットワークを使わずに実行したい場合は `--offline` を指定してください。

::: tip 再現性
URL の内容は `tnpm-lock.json` に固定されません。ビルドを再現できるようにするには、バージョン付きの URL を使うか、パッケージとしてインストールしてください。
:::

## 注意

- これらの機能はファイルを直接実行したときだけ使えます。`package.json` の `node ...` スクリプトには適用されません。
- import したコードは通常のユーザー権限で実行されます。サンドボックスではありません。
- Deno の API、import map、URL をエントリーにした実行、型検査には対応していません。
