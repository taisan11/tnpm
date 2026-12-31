# 対応範囲と制限

tnpm は npm の完全な置き換えではありません。導入前に次の違いを確認してください。

## npm との主な違い

- lockfile は `tnpm-lock.json` です。npm の `package-lock.json` は読み書きしません。
- 既定の配置は `node-linker=isolated` です。従来の巻き上げ配置は `--node-linker=hoisted` または `.npmrc` の `node-linker=hoisted` で選べます。
- 依存パッケージのインストールスクリプトは既定で許可リスト制です。詳しくは [セキュリティと診断](security-and-diagnostics.md) を参照してください。
- 公開後の新しいバージョンは、既定で 12 時間待ってから使います（`minimum-release-age=720`）。
- `engines.npm` は tnpm のバージョンとして扱いません。

## 対応している機能

- 依存のインストール・削除・更新、`ci`、`outdated`、`prune`
- `npm:` エイリアス、`jsr:` パッケージ、`file:` ディレクトリ / tarball、HTTP(S) tarball、Git 依存
- `peerDependencies` と `peerDependenciesMeta`（既定で自動解決）
- workspaces（`package.json`、`pnpm-workspace.yaml`、`tnpm-workspace.yaml`）と `--filter`
- ルートの `overrides`、`trustedDependencies`
- `os` / `cpu` / `libc` によるプラットフォーム判定と `engines` の確認
- `run`・`exec`・`create`・`init`、スクリプトの pre / post フック
- JavaScript / TypeScript の直接実行と、HTTP(S) / `jsr:` / `npm:` import
- `login` / `logout` / `whoami`、`pack` / `publish` / `dist-tag`
- グローバルインストール（install / uninstall / update / outdated / ls）
- `audit`、`verify`、`why` / `explain`、`rebuild`、`cache`、`version`、`alias`、`upgrade`

## 未対応・制限

- `unpublish`、`deprecate`、`owner` / `access` / `token` 管理はありません。
- provenance / OIDC trusted publishing には対応していません。
- `pack` / `publish` はローカルディレクトリのみ対応です。bundled dependencies の梱包や workspace の一括公開はできません。
- `audit fix` はありません。監査結果の自動修正は行いません。
- `npm config set` / `npm config edit` はありません。設定ファイルは直接編集してください。
- Git 依存は submodule とリポジトリ内の `file:` 依存に対応していません。
- Windows の workspace リンクには symlink を作成できる権限（Developer Mode など）が必要です。
- `node-linker=isolated` では、共有ストアとプロジェクトを同じディスク／ボリュームに置く必要があります。
- `fund` は URL を表示するだけでブラウザは開きません。

その他の詳細は各ガイドを参照してください。

## 関連ページ

- [インストールと lockfile](install-and-lockfile.md)
- [workspaces と依存ソース](dependency-sources.md)
- [セキュリティと診断](security-and-diagnostics.md)
- [ランナー](runner.md)
