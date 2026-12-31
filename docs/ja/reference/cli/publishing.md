# 認証と公開

npm 互換レジストリへのログイン、パッケージの梱包・公開、タグ管理です。詳しくは [認証と公開](../../publishing.md) を参照してください。

## `login` / `adduser` {#login}

```sh
tnpm login
tnpm login --registry https://registry.example.com/ --scope @team
tnpm login --auth-type=legacy
tnpm adduser --auth-type=legacy
```

既定はブラウザで認証する Web ログインです。表示された URL を開いてください。`--auth-type=legacy` はユーザー名とパスワードを入力します。認証情報はユーザーの `.npmrc` に保存します。

## `logout` / `whoami` {#logout}

```sh
tnpm whoami
tnpm whoami --json
tnpm logout
```

`whoami` はログイン中のユーザー名を表示します。`logout` は保存された認証情報を削除します。

## `pack` {#pack}

```sh
tnpm pack
tnpm pack ./packages/widget --pack-destination ./artifacts
tnpm pack --dry-run --json
```

ローカルディレクトリを npm 形式の tarball にまとめます。`--dry-run` ではファイルを保存しません。含まれるファイルや除外対象は [認証と公開](../../publishing.md) を参照してください。`--dry-run` でも前処理のスクリプトは実行されるため、避けたい場合は `--ignore-scripts` も指定します。

## `publish` {#publish}

```sh
tnpm publish --dry-run --ignore-scripts
tnpm publish --access=public
tnpm publish ./packages/widget --tag=next --otp=123456
```

パッケージをレジストリに公開します。`name` と正規形の `version` が必要です。`private: true` のパッケージは公開できません。`publishConfig` には `registry` / `tag` / `access` を書けます。CLI の指定が優先されます。

## `dist-tag` {#dist-tag}

```sh
tnpm dist-tag ls @team/widget
tnpm dist-tag add @team/widget@1.2.3 next
tnpm dist-tag rm @team/widget next
```

公開済みパッケージのタグを表示・追加・削除します。`add` には完全なバージョンが必要です。変更には認証が必要です。`--dry-run` は使えません。

## 共通のオプション

| オプション | 説明 |
| --- | --- |
| `--registry URL` | 対象のレジストリ |
| `--auth-type web\|legacy` | ログイン方法 |
| `--scope @team` | ログインに使うスコープ |
| `--otp CODE` | ワンタイムパスワード |
| `--tag TAG` | 公開・タグの名前 |
| `--access public\|restricted` | 公開範囲 |
| `--dry-run` | `pack` / `publish` で保存・送信しない |
| `--pack-destination PATH` | `pack` の保存先 |
