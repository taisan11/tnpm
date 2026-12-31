# ベンチマーク

tnpm の速度を npm や Bun と比較するための計測スクリプトです。結果は GitHub のリポジトリに保存しています。

## 実行

```sh
cargo build --release
npm --prefix benchmarks install --ignore-scripts --no-audit --no-fund
node benchmarks/bench.mjs
```

条件を指定して実行できます。

```sh
node benchmarks/bench.mjs --samples=50
node benchmarks/bench.mjs --tools=tnpm,bun
node benchmarks/bench.mjs --filter='warm cache'
node benchmarks/install.mjs --samples=20 --warmup=3
```

## 計測内容

- コマンドの起動時間（`ls`、`view`、`version` など）
- キャッシュがある状態・ない状態でのインストール
- 依存解決の性能
- レジストリキャッシュの性能

ローカルで計測する場合は、ローカルの HTTP サーバーと固定のフィクスチャを使います。公開の npm レジストリに接続する計測は `--live` を指定したときだけ実行します。

## 結果と詳細

計測条件、コマンドの詳細、過去の結果は [benchmarks/README.md](https://github.com/taisan11/tnpm/blob/main/benchmarks/README.md) と [結果の索引](https://github.com/taisan11/tnpm/blob/main/benchmarks/results/README.md) を参照してください。
