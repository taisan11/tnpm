# 調査と診断

## `ls` {#ls}

```sh
tnpm ls
tnpm ls --all
tnpm ls --depth=1 --json
tnpm ls react
tnpm ls -g
```

インストール済みの依存を表示します。既定では直接依存だけです。`--all` / `-a` で推移依存も表示し、`--depth=N` で深さを指定できます。必須の依存が欠けている場合やバージョンが合わない場合は終了コード 1 になります。

## `view` {#view}

```sh
tnpm view react
tnpm view react version
tnpm view 'react@^19' dist.tarball --json
tnpm view jsr:@luca/cases version
```

レジストリの情報を表示します。`--json` で JSON 出力、`--no-cache` でキャッシュを使わず取得します。バージョン・タグ・範囲を指定でき、フィールドはドット区切りや配列の添字で指定できます。パッケージ名を省略するか `.` を指定すると、`package.json` の名前を使います。

## `explain` / `why` {#explain}

```sh
tnpm why react
tnpm explain 'react@^19' --json
tnpm explain node_modules/parent/node_modules/react
```

`tnpm-lock.json` をもとに、そのパッケージを必要としている依存と、ルートからの経路を表示します。実際の `node_modules` を調べるコマンドではありません。見つからない場合はエラーになります。

## `audit` {#audit}

```sh
tnpm audit
tnpm audit --omit=dev --audit-level=high
tnpm audit --json --audit-level=none
```

lockfile にあるレジストリの依存を脆弱性データベースに照会します。`node_modules` は不要です。`--audit-level` は失敗にする深刻度の閾値です（`info` / `low` / `moderate` / `high` / `critical` / `none`）。自動修正はありません。`--offline` では使えません。

## `verify` {#verify}

```sh
tnpm verify
tnpm verify --json
```

インストール後にファイルが変更されていないか、共有キャッシュが壊れていないかを確認します。問題があれば終了コード 1 になります。

## `fund` {#fund}

```sh
tnpm fund
tnpm fund --json
```

インストール済みの依存の `funding` に書かれた支援先 URL を表示します。ブラウザは開きません。パッケージを指定して絞り込むことはできません。

## 関連ページ

- [セキュリティと診断](../../security-and-diagnostics.md)
- [出力と進捗](../../cli-output.md)
