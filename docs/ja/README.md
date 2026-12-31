# ドキュメント

tnpm のドキュメントです。[トップ](/ja/) / [はじめに](getting-started.md) / [コマンド一覧](reference/cli/index.md)。

## はじめに

- [はじめに](getting-started.md): インストールから最初の操作まで
- [インストール](installation.md): インストール方法と対応環境
- [コマンド一覧](commands.md): よく使うコマンドと例
- [CLI リファレンス](cli.md): コマンドとオプションの一覧

## 使い方

- [インストールと lockfile](install-and-lockfile.md): インストールの仕組みと `tnpm-lock.json`
- [workspaces と依存ソース](dependency-sources.md): workspaces、ローカル / Git / URL 依存、overrides、グローバルインストール
- [package.json](reference/package-json.md): 依存・scripts・workspaces・公開設定
- [.npmrc](reference/npmrc.md): 設定ファイルの書き方と主な項目
- [JSR と URL import](jsr-and-url-imports.md): `jsr:` パッケージと実行時の import
- [ランナー](runner.md): JavaScript / TypeScript の直接実行
- [TypeScript ツールチェーン](toolchain.md): `tsc` の自動置き換え
- [認証と公開](publishing.md): login・pack・publish・dist-tag
- [セキュリティと診断](security-and-diagnostics.md): 依存スクリプト、監査、検証、調査
- [出力と進捗](cli-output.md): 結果表示、色、進捗
- [対応範囲と制限](compatibility.md): npm との違い

## その他

- [tnpm の仕組み](architecture.md): lockfile、配置、キャッシュの概要
- [ベンチマーク](benchmarks.md): 計測方法と結果
- [開発と検証](development.md): ビルド、テスト、リリース
- [コーディングエージェント向けガイド](https://github.com/taisan11/tnpm/blob/main/AGENTS.md)
