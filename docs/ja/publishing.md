# 認証とパッケージ公開

npm 互換レジストリへのログイン、パッケージの梱包・公開、タグの管理ができます。

## ログイン

```sh
tnpm login
tnpm login --registry https://registry.example.com/npm/ --scope @team
tnpm login --auth-type legacy
tnpm adduser --auth-type legacy
tnpm whoami
tnpm logout
```

- 既定は Web ログインです。表示された URL をブラウザで開いて認証します。ブラウザは自動で開きません。
- `--auth-type legacy` ではユーザー名とパスワードを入力します。
- 認証情報はユーザーの `.npmrc`（既定は `~/.npmrc`）に保存します。プロジェクトの `.npmrc` は変更しません。
- `--scope @team` を指定すると、チームのレジストリと認証情報を保存します。
- `logout` は保存した認証情報を削除し、トークンを失効させます。
- `whoami` はログイン中のユーザー名を表示します。

認証情報は `//host/path/:_authToken` のようにレジストリのスコープを付けて保存されます。無関係なサイトに送られることはありません。

## 公開前の確認

```sh
tnpm pack --dry-run
tnpm pack --dry-run --json
```

`pack` はパッケージを npm 形式の tarball にまとめます。`--dry-run` では保存しません。`--pack-destination` で保存先を指定できます。

含まれるファイル:

- `package.json`、README、LICENSE、`main`、`bin`
- `files` に書かれたパスや glob に一致するファイル
- `files` がない場合は `.npmignore`（なければ `.gitignore`）に従って選択されたファイル

`files` を指定した場合は、ルートの `.npmignore` / `.gitignore` より `files` が優先されます。

次のファイルは公開されません。

- `node_modules`、`.git` / `.hg` / `.svn` / `.tnpm`
- `.npmrc`、ignore ファイル、`.env` / `.env.*`
- `*.pem`、`*.key`、`id_rsa`、`id_ed25519`
- 既存の `*.tgz`、lockfile、`.DS_Store`、ログファイル
- symlink

これらは強制除外です。`files` に書いても含まれません。秘密情報が含まれていないか、`--dry-run` で必ず確認してください。

## 公開

```sh
tnpm publish --dry-run
tnpm publish --dry-run --ignore-scripts
tnpm publish
tnpm publish --access public
tnpm publish ./packages/widget --tag next --otp 123456
```

- 対象はローカルディレクトリです。省略するとカレントディレクトリを使います。
- `name` と正規形の `version` が必要です。
- `private: true` のパッケージは公開できません（`pack` は可能です）。
- `workspace:` を含む依存は、公開前に書き換えてください。
- `--dry-run` は送信しませんが、前処理のスクリプトは実行されます。副作用を避けたい場合は `--ignore-scripts` も指定します。
- `publish` は tarball をローカルに保存しません。

### publishConfig

```json
{
  "publishConfig": {
    "registry": "https://registry.example.com/",
    "tag": "next",
    "access": "public"
  }
}
```

`registry` / `tag` / `access` の文字列だけ設定できます。CLI の指定が優先されます。`--access restricted` はスコープ付きパッケージでのみ使えます。

### ビルドスクリプト

pack / publish では次のスクリプトを実行します。

- `pack`: `prepack` → `prepare` → 作成 → `postpack`
- `publish`: `prepublishOnly` → `prepack` → `prepare` → 作成 → 送信 → `publish` → `postpublish`

`--ignore-scripts` または `ignore-scripts=true` で無効にできます。

### 二要素認証

公開時に 2 要素認証が必要な場合、表示される案内に従うか `--otp CODE` を指定します。対話モードではワンタイムパスワードの入力を求められます。

## dist-tag

```sh
tnpm dist-tag ls @team/widget
tnpm dist-tag ls @team/widget --json
tnpm dist-tag add @team/widget@1.2.3 next
tnpm dist-tag rm @team/widget next
```

公開済みパッケージのタグを表示・追加・削除します。`add` のバージョンは完全なバージョン番号で指定します。タグを省略すると `--tag`、設定の `tag`、`latest` の順で使います。変更には認証が必要です。

## 対応していないこと

- `unpublish` / `deprecate` / `owner` / `access` / `token` / `profile` の管理
- provenance / OIDC trusted publishing
- Git や URL からの直接の pack / publish
- bundled dependencies の梱包
- workspace の一括公開

## 関連ページ

- [.npmrc](reference/npmrc.md)
- [出力と進捗](cli-output.md)
