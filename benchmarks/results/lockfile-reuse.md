# 既存 lockfile の再利用時に深いコピーを省略

読み込んだ lockfile の所有権を resolver に渡し、再利用できる場合はその場で不要な項目を取り除く。既存のルート・依存・peer の検証、分類、ファイル形式はそのまま。検証エラー時は項目を変更せず、従来どおり再解決に使えることをテストした。

比較元は `2f90028`。両方とも `cargo build --release --locked`、Linux x86_64 / Intel Xeon / Rust 1.100.1 / Node 24.22.3。オフラインの同じ合成グラフを交互に実行し、ファイル準備・結果検証を除いた CLI の中央値を比較した（ms、各 2 warmups）。

| workload | パッケージ | 初回（前 → 後） | 再測定（前 → 後） | ビルド終了後、CPU 固定（前 → 後） |
| --- | ---: | ---: | ---: | ---: |
| lock-only | 1,000 | 16.88 → 15.72 | 16.45 → 15.23 | 19.01 → 18.55 |
| lock-only | 5,000 | 49.96 → 67.27 | 47.84 → 44.34 | 47.40 → 43.02 |
| no-op | 1,000 | — | 45.99 → 44.86 | 44.89 → 44.09 |
| no-op | 5,000 | — | 203.47 → 212.04 | 199.77 → 197.98 |

lock-only は 21 / 31 / 41 サンプル、no-op は 21 / 31。ビルド終了後の 5,000 件 lock-only は 41 ペア中 38 ペアで短縮。最初の 5,000 件は逆方向で、同時に別の release ビルドが動いていた。5,000 件の no-op とテールには一貫した改善を確認できず、コールドインストールへの効果もここからは分からない。

```sh
node benchmarks/graph.mjs --before=/path/to/base --after=/path/to/changed --mode=lock --sizes=1000,5000 --samples=41 --output=reuse-lock.json
node benchmarks/graph.mjs --before=/path/to/base --after=/path/to/changed --mode=noop --sizes=1000,5000 --samples=31 --output=reuse-noop.json
```

使った知見: [Rust の最適化記事](https://tayu0110.hatenablog.com/entry/2024/11/02/033057) を参考に処理そのものを減らし、データ構造や ABI の変更より先に所有権でコピーを回避した。
