# リンカーでの重複した到達性判定を省略

hoisted / isolated とも、インストール対象を最初に絞り込んだ時点で到達性は確定している。準備中に optional の展開・インポートが失敗して対象が減った場合にだけグラフを作り直し、到達不能な依存を除く。失敗時のプルーニングを両リンカーの統合テストで確認した。整合性やパスの検査は変更していない。

同一コミットの変更前後を release ビルドし、Linux x86_64 / Intel Xeon / Rust 1.100.1 / Node 24.22.3 で交互に計測。時間は起動を含む中央値（ms）。グラフと UTF-8 JSON の検証、fixture 作成、ファイルの削除は計測外。

| オフライン workload | 1 回目（変更前 → 後） | 2 回目（変更前 → 後） |
| --- | ---: | ---: |
| hoisted no-op、1,000 packages | 45.59 → 44.41 | 61.92 → 60.30 |
| hoisted no-op、5,000 packages | 195.58 → 190.49 | 250.37 → 228.76 |
| isolated warm、500 packages | 170.11 → 165.34 | 172.91 → 169.83 |

hoisted はスコープ付き循環グラフで 31 サンプル、isolated は抽出済みの合成 fixture から初期化したファイルインデックスを再利用し 21 サンプル。どちらも 2 warmups、ネットワークなし。各実行内で比較すること。別実行間の絶対時間には実行時の負荷差があり、コールドインストールや実プロジェクトへの外挿はしていない。

```sh
node benchmarks/graph.mjs --before=/path/to/base --after=/path/to/changed --mode=noop --sizes=1000,5000 --samples=31 --output=hoisted.json
node benchmarks/isolated.mjs /path/to/base /path/to/changed isolated.json 500 21
```

使った知見: [Adacotech のプロファイリング記事](https://techblog.adacotech.co.jp/entry/2026/05/01/175559) のとおり、推測だけでなく実処理を測り、[アルゴリズムを優先する Rust 最適化記事](https://tayu0110.hatenablog.com/entry/2024/11/02/033057) を参考に、グラフ構築自体を省いた。
