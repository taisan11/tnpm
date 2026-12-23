# CLI リファレンス

追加のインストールオプション:

- `-g` / `--global`: ユーザー領域へのグローバル install / uninstall / update / outdated / ls。
- `-w NAME_OR_PATH` / `--workspace NAME_OR_PATH`: workspace の選択（複数回可）。`--workspaces` / `-r` / `--recursive`: すべてを選択。`--filter` / `-F SELECTOR`: 名前・glob・パス・`pkg...`（依存先）・`...pkg`（依存元）・`!` 除外で選択。`run` のスクリプト名より前に指定します。
- `--engine <node|bun>`: [JavaScript の実行エンジン](runner.md#エンジンの選択)を切り替えます。
- `--engine-strict`: 対象の engines の不一致をエラーにします（`--force` で警告）。
- `--node-linker hoisted|isolated`: インストール時の配置方式（既定 `isolated`）。`~/.npmrc` の `node-linker` でも設定できます。
- `--minimum-release-age MINUTES`: 新規リリースの待機時間（既定 720 分）。`0` で無効。
- `--advisory-check off|on|required` / `--advisory-url URL`: OSV の既知マルウェア照合。
- `--security-scanner PACKAGE`: Bun 互換セキュリティスキャナー。
- `--build-sandbox` / `--no-build-sandbox`: 許可済み依存ビルドのサンドボックス化。
- `--store-dir PATH`: 共有の展開済みパッケージストア。`~/.npmrc` の `store-dir` でも設定できます。

詳しくは [workspaces と依存ソース](dependency-sources.md) を参照してください。

```text
tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]
```

引数なし、または `-h` / `--help` でヘルプを表示します。組み込みコマンドとその別名を優先し、一致しない最初の名前は `package.json` のスクリプトとして `run` と同様に実行します。組み込みと同名のスクリプトは `tnpm run install` のように指定します。存在しないスクリプトはエラーです。`run` と同様に、スクリプトが存在せず指定が対応する JS / TS ファイル名の場合はファイルを実行します（[ランナー](runner.md)）。

## 引数の解釈

- 値を取るオプションは `--registry url` と `--registry=url` の両形式を使えます。`-p` / `-c` も別引数または `-p=value` / `-c=value` で指定できます。
- 真偽値オプションは `--ignore-scripts=false` や `--production=true` のように値を指定でき、`--no-ignore-scripts` のような否定形も使えます（対応するもののみ）。
- npm のスコープ付き設定は `--@scope:registry=URL`、`--//host/path/:_authToken=TOKEN` のように CLI から直接指定できます。`--cache`、`--script-shell`、`--save-prefix`、`--cafile`、`--certfile`、`--keyfile`、`--node-options` も npm 設定値として受理します。
- `run`、`exec` / `x`、`create` の最初の対象、および省略形のスクリプト名より後は、オプションを含めて子プロセスに転送します。直後の `--` は取り除きます。tnpm 自体のオプションは対象より前に置いてください。
- 明示的な `--` 以降は tnpm のオプションとして解釈しません。`run -- test --watch` のように対象を `--` の後に置くこともできます。それ以外のコマンドでは転送引数が使用できない場合があります。
- `ls` / `prune` の `--all`、`ls` の `--depth`、`version` 固有、`update --latest`、`outdated --plain` は対応コマンドの**後**に指定します。その他の共通オプションは対象の前に置けます。
- パーサーが受理することとコマンドに効果があることは異なります。下表の「対象」は実際にその設定を利用する機能です。未知のオプションはエラーです。

### コマンド別名

npm でよく使われる別名も組み込みコマンドとして解決します。

- `install`: `i`, `add`, `in`, `ins`, `inst`, `insta`, `instal`, `isnt`, `isnta`, `isntal`, `isntall`
- `uninstall`: `remove`, `rm`, `r`, `un`, `unlink`
- `update`: `u`, `up`, `udpate`（`upgrade` は tnpm 自身の更新コマンドのため npm の別名にはしません）
- `ls`: `list`、`view`: `info`, `show`, `v`、`rebuild`: `rb`、`run`: `run-script`
- `ci`: `clean-install`, `ic`, `install-clean`, `isntall-clean`、`dist-tag`: `dist-tags`
- `dist-tag` の操作名も `ls`/`list`/`l`/`sl`、`add`/`a`/`set`/`s`、`rm`/`remove`/`r`/`del`/`d` を受け付けます。

```sh
tnpm run --ignore-scripts build -- --watch
tnpm build --watch   # 同じく --watch はスクリプトに渡す
tnpm exec --package=typescript -- tsc --version
tnpm create vite my-app --template react
tnpm ls --depth=1 --json
```

## コマンド

| コマンド | 内容 |
| --- | --- |
| `install [PACKAGE...]`、`i`、`add` | 依存を解決・配置。パッケージ指定時は宣言にも追加。 |
| `uninstall PACKAGE...`、`remove`、`rm` | 指定した宣言と不要な依存を削除。 |
| `ci` | `package.json` と `tnpm-lock.json` の整合性を検証してクリーンインストール。パッケージ指定と `--package-lock-only` は不可。 |
| `update [PACKAGE...]` | 既存の宣言範囲で依存を更新。`--latest` は直接依存の宣言も更新。 |
| `outdated [PACKAGE...]` | 直接依存の current / wanted / latest を表示。更新候補がある場合は終了コード 1。 |
| `prune [PACKAGE...]` | 不要な依存を除去。`--all` は `node_modules` 全体を削除。 |
| `ls [PACKAGE...]` | インストール済み依存を一覧表示。通常は直接依存のみ。 |
| `explain QUERY...`、`why` | lockfile の依存経路と要求元を表示。名前・name@range・node_modules パス、`--json` に対応。 |
| `rebuild [QUERY...]` | 既存依存の bin を再生成し、許可された依存の lifecycle / ネイティブビルドを再実行。通信・manifest / lockfile 更新なし。 |
| `audit` | ロックされたレジストリ依存の脆弱性を検査。`--json`、`--omit`、`--audit-level` に対応。自動修正なし。 |
| `verify` | インストール済みファイルの改ざんと共有ストアの整合性を検証。`--json` 対応。 |
| `fund` | インストール済み依存の funding URL を一覧表示。ブラウザは開かず、パッケージ引数も未対応。 |
| `run [SCRIPT] [ARGS...]` | スクリプトと pre/post フックを実行。対象省略時はスクリプト一覧。 |
| `exec [OPTIONS] [BINARY] [ARGS...]`、`x` | ローカル bin を優先し、必要ならパッケージを取得して実行。 |
| `create [OPTIONS] NAME [ARGS...]` | `create-NAME` initializer を取得・実行。NAME は必須。 |
| `init [PATH]` | 指定ディレクトリに `package.json` を初期化。PATH はローカルパス。 |
| `version [RELEASE]` | バージョン一覧を表示、または SemVer / `major` / `minor` / `patch` / `premajor` / `preminor` / `prepatch` / `prerelease` / `from-git` に更新。 |
| `view [PACKAGE] [FIELD...]` | レジストリのメタデータを表示。PACKAGE 省略または `.` はローカルの名前を使用。フィールドはドット・配列添字を指定可能。 |
| `get [KEY...]` | npm 設定を表示。認証情報などの秘密は非表示。 |
| `login` / `adduser` / `logout` / `whoami` | Web / legacy 認証、user npmrc への保存・削除、ユーザー名の表示。 |
| `pack [DIRECTORY]` / `publish [DIRECTORY]` | ローカルパッケージの梱包・公開。`--dry-run` で内容確認。 |
| `dist-tag <ls [PACKAGE]\|add PACKAGE@VERSION [TAG]\|rm PACKAGE TAG>` | 公開済みパッケージの配布タグを表示・追加・削除。 |
| `cache [rm]` | tnpm キャッシュ容量を表示、または `rm` で全 tnpm キャッシュを削除。 |
| `upgrade` | tnpm 自身を GitHub Release の最新安定版へ更新。引数なし。 |

詳細な制約や例は [コマンドリファレンス](commands.md)、出力形式は [CLI 出力](cli-output.md) を参照してください。

## 共通オプション

| オプション | 対象・動作 |
| --- | --- |
| `-h`, `--help` | ヘルプを表示して終了。スクリプト等の対象より後では子プロセスに渡す。 |
| `-V`, `-v`, `--version` | tnpm 自体のバージョンを表示して終了。`version` コマンドとは別。 |
| `--json` | 対応コマンドの結果を JSON で出力。`run` は一覧表示に適用し、`exec` / `create` は子プロセスの出力形式を変更しない。 |
| `--registry URL` | レジストリを使用するコマンドの URL を指定。スコープ設定・認証の詳細は [npmrc](npmrc.md)。 |
| `--userconfig PATH` | 読み込む user npmrc を指定。 |
| `--globalconfig PATH` | 読み込む global npmrc を指定。 |
| `--prefix PATH` | ローカルコマンドのプロジェクトディレクトリを指定。`-g` と併用するとグローバル prefix になります。 |
| `--color[=auto\|always\|never]` / `--no-color` | 色の出力を制御します。`--color` 単体は always と同じです。 |
| `--loglevel LEVEL` | `silent` / `error` / `warn` / `notice` / `http` / `info` / `verbose` / `silly` を受理します。`silent` / `error` / `warn` では進捗と最終フッターを抑制します。 |
| `--silent`, `-s` / `--quiet`, `-q` / `--verbose` | `--loglevel=silent` / `warn` / `verbose` の別名です。 |
| `--no-audit`, `--audit[=BOOL]` | 互換用に受理し設定値として保持します。tnpm は install 後に自動 audit しません。 |
| `--no-fund`, `--fund[=BOOL]` | 互換用に受理し設定値として保持します。tnpm は install 後に自動で funding を表示しません。 |
| `--no-progress`, `--progress[=BOOL]` | 進捗表示を無効化します。 |
| `--no-package-lock`, `--package-lock[=BOOL]` | 互換用に受理します。tnpm は npm の `package-lock.json` を読み書きしません。 |
| `--foreground-scripts`, `--bin-links`, `--install-links`, `--prefer-offline`, `--prefer-online`, `--update-notifier` | 互換用に真偽値設定として受理します。 |
| `--provenance`, `--no-provenance` | 真偽値設定として受理します。`true` の publish は未対応エラー、`false` は通常どおり動作します。 |
| `--@scope:registry=URL` など | スコープ付きレジストリ・認証設定を CLI から上書きします。値は `get` で秘密情報を除いて確認できます。 |
| `--node-linker hoisted\|isolated` | install / ci / update / uninstall の配置方法。既定は isolated。 |
| `--store-dir PATH` | 展開済みパッケージの共有キャッシュディレクトリ（絶対パス）。 |
| `--no-cache` | `view` や install 系のレジストリ／パッケージキャッシュを読み書きせず、`exec` / `create` は再解決。install 系では `--offline` と併用不可。 |
| `run --no-cache FILE` | 直接実行の URL ソースを再取得し、ランナー用の隔離パッケージを再解決。URL ソースの永続キャッシュは読み書きしない。 |

設定の優先順位は既定値 < global npmrc < user npmrc < project npmrc < `npm_config_*` 環境変数 < CLI です。全オプションが npmrc 設定に対応するわけではありません。

## 依存の操作・実行オプション

| オプション | 対象・動作 |
| --- | --- |
| `-D`, `--save-dev` | `install PACKAGE...` の保存先を `devDependencies` にする。 |
| `-O`, `--save-optional` | `install PACKAGE...` の保存先を `optionalDependencies` にする。`-D` と両方指定した場合はこちらを優先。 |
| `-P`, `--save-prod` | `install PACKAGE...` の保存先を `dependencies` にする。後から指定した保存先フラグが優先されます。 |
| `-E`, `--save-exact` | `install PACKAGE...` や `update --latest` で完全一致バージョンを保存。 |
| `--save-prefix PREFIX` | `install PACKAGE...` で範囲を新規保存する際の接頭辞（既定 `^`）。 |
| `-S`, `--save` | 互換用に受理するフラグ。追加の動作はない。 |
| `--no-save` | install / uninstall / update で manifest と lockfile を保存しない。依存の配置は通常どおり行う。 |
| `--package-lock-only` | install / uninstall / update で解決・保存のみ行い、`node_modules` を変更しない。名前に反して npm の `package-lock.json` は扱わず、`tnpm-lock.json` を使う。`--no-save` 併用時は保存もしない。`ci` / `prune` では不可。 |
| `--omit TYPES` | install / ci / update / prune / audit で `dev`、`optional`、`peer`、`prod` の配置を省略。カンマ区切り・複数回指定に対応（例 `--omit=dev --omit=optional`）。lockfile から依存を削除する指定ではない。 |
| `--include TYPES` | `--omit` や `NODE_ENV=production` による省略を、指定した種類について打ち消す。 |
| `--no-optional` | `--omit=optional` の別名です。 |
| `--only prod\|dev` | `--only=prod` は `dev`/`optional`/`peer` を、`--only=dev` は `prod`/`optional`/`peer` を省略する旧来の npm フラグです。 |
| `--production` | install 系で dev 依存の配置を省略。`--include=dev` で打ち消せます。 |
| `--install-strategy hoisted\|nested\|shallow\|linked` | `hoisted` は `--node-linker=hoisted`、それ以外は `--node-linker=isolated` に対応させます。 |
| `--ignore-scripts` | install 系ではライフサイクルフックを無効化。`run` では明示スクリプトを実行し pre/post のみ無効化。`version` でもフックを無効化。 |
| `--trust PACKAGE` | install 系 / exec / create / rebuild で組み込み・ルート manifest の許可リストを実行中だけ拡張。複数回可。実際のパッケージ名を指定。永続保存なし。 |
| `--legacy-peer-deps` | install 系で peer 依存の解決・検証を無効化。 |
| `--no-legacy-peer-deps` | install 系で peer の自動解決・検証を有効化（既定）。不一致は警告。 |
| `--strict-peer-deps` | peer 解決を有効化し、バージョン不一致をエラーにする。 |
| `-f`, `--force` | install 系で strict 指定時も peer バージョン不一致を許可。必須 peer の欠落などは許可しない。 |
| `--offline` | install 系でネットワーク取得にフォールバックしない。必要なキャッシュがなければエラー。`--no-cache` とは併用不可。 |
| `run --offline FILE` | 直接実行の HTTP(S) / jsr: / npm: import を保存済みソース・依存だけで解決する。スクリプト自身の通信は制限しない。 |
| `--if-present` | `run` で指定したスクリプトがない場合に成功する。 |
| `-y`, `--yes` | 互換用フラグ。`init` は元から非対話で既定値を使用し、`exec` / `create` も確認プロンプトを出さない。 |
| `-p`, `--package PACKAGE` | `exec` / `create` の実行用パッケージを指定。複数回指定可能。 |
| `-c`, `--call COMMAND` | `exec` / `create` で実行するコマンド文字列を指定。 |

## コマンド固有オプション

認証系は `--auth-type web|legacy` / `--scope SCOPE`、認証・公開・タグ操作は `--otp CODE` に対応します。`publish` は `--tag TAG` / `--access public|restricted`、`pack` / `publish` は `--dry-run`、`pack` は `--pack-destination PATH` に対応します。`--dry-run` はフックを止めないため、必要に応じて `--ignore-scripts` も指定してください。[認証と公開の詳細・制限](publishing.md)。

`run --parallel` / `--concurrency N` / `--topological` は workspace 選択が必須で、スクリプト名より前に指定します。`--concurrency` は並列実行を有効にし、N は正整数です。`--topological` は選択内の workspace の通常・開発・optional 依存を依存先から実行します。詳細は [workspaces](dependency-sources.md#workspaces)。

`audit --audit-level LEVEL` は info（既定）/ low / moderate / high / critical / none を指定します。閾値以上の advisory があれば終了コード 1。none でも通信・整合性エラーは失敗します。

| オプション | 対象・動作 |
| --- | --- |
| `-a`, `--all` | `ls`: 推移的依存を含む。`prune`: `node_modules` 全体を削除。`prune` ではパッケージ指定、`--omit`、`--production` と併用不可。 |
| `--depth N` | `ls` の最大表示深度を非負整数で指定。既定は直接依存のみ（パッケージ名による絞り込みや `--all` 時を除く）。 |
| `--latest` | `update` で直接依存を `latest` タグへ更新し、宣言範囲も書き換える。 |
| `--plain` | `outdated` の表を枠・色なしで表示。 |
| `--preid ID` | `version` の prerelease 識別子を指定。 |
| `--no-git-tag-version` | `version` 更新時に Git のコミット・タグ作成を行わない。 |
| `--allow-same-version` | `version` で現在と同じバージョンの指定を許可。 |

## 出力と終了コード

通常の結果は stdout、進捗・警告・エラーと最終ビルド情報は stderr です。終了コードは成功時 0、エラーや更新候補のある `outdated` は 1。`run` 等で実行した子プロセスの失敗コードは可能な範囲で引き継ぎます。色は端末ごとに判定し、`NO_COLOR` で無効化できます。[出力形式の詳細](cli-output.md)。
