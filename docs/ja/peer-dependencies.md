# peerDependencies

tnpm は `peerDependencies` を既定で自動的に解決します。プラグインと本体のように、一緒に使う必要があるパッケージを扱うための仕組みです。

## 既定の動作

- 必須の peer がインストールされていなければ、自動的に取得します。
- 複数のパッケージが同じ peer を必要とする場合は、できるだけ共通のバージョンを使います。
- バージョンが合わない場合は警告を出して続行します。インストールは失敗しません。
- `peerDependenciesMeta` の `"optional": true` は自動取得しません。他の依存として入っている場合だけバージョンを確認します。

## オプション

| 指定 | 動作 |
| --- | --- |
| （既定） | peer を自動解決し、バージョン不一致は警告 |
| `--strict-peer-deps` | バージョン不一致をエラーにする |
| `--legacy-peer-deps` | peer の自動解決と確認をしない |
| `--force` | `--strict-peer-deps` でもバージョン不一致を警告だけにする |
| `--omit=peer` | peer を解決・記録するが、ディスクには配置しない |

`strict-peer-deps` / `legacy-peer-deps` / `force` は `.npmrc` でも設定できます。

lockfile を作ったときと同じ設定で `tnpm ci` を実行してください。`--legacy-peer-deps` を使ったプロジェクトでは、`ci` にも同じ指定が必要です。

## 例

```sh
tnpm install --strict-peer-deps
tnpm install --legacy-peer-deps
tnpm ci --legacy-peer-deps
```

`tnpm ls --all` は、peer の要件を満たしていない依存を `invalid` と表示します。
