# 開発と検証

tnpm の開発に参加するための手順です。

## 必要な環境

- Rust 2024 edition 対応のツールチェーン
- C コンパイラー
- Node.js（ベンチマークを実行する場合）

## ビルドとチェック

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## テスト

CLI のテストは `tests/commands/` にあります。外部の npm レジストリは使わず、ローカルの HTTP サーバーで動作を確認します。

```sh
cargo test --test commands
cargo test --test commands commands::install::
```

## ベンチマーク

ベンチマークの実行方法は [ベンチマーク](benchmarks.md) を参照してください。

## リリース

`Cargo.toml` のバージョンと `Cargo.lock` を更新してコミットし、`v<version>` 形式のタグを push します。GitHub Actions が各プラットフォーム向けの実行ファイルと `SHA256SUMS` を作成し、GitHub Releases に公開します。

タグのバージョンと `Cargo.toml` のバージョンが一致しない場合は公開されません。

## 関連ページ

- [tnpm の仕組み](architecture.md)
- [ベンチマーク](benchmarks.md)
- [コーディングエージェント向けガイド](https://github.com/taisan11/tnpm/blob/main/AGENTS.md)
