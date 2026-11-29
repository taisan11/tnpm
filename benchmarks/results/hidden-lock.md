# hidden lock の JSON 割り当てを減らす

## 調べ方と変更

`TNPM_PROFILE=1` で 5,000 パッケージの no-op install（通信・展開・スクリプトなし）を確認した。代表例では materialize の `scan_schedule_ms` が 79.0 ms、`validation_ms` が 45.3 ms、`hidden_lock_ms` が 9.4 ms。これらはフェーズ全体の値であり、例えば validation にはビルド状態の読み込みだけでなくパス検証も含まれる。

- **書き込み:** `node_modules/.tnpm-lock.json` の生成では、lockfile 全体の複製と、選択パッケージを JSON オブジェクトに再度複製する処理をしていた。hoisted / isolated install と rebuild を、既存エントリを参照したまま JSON 化する書き込み処理に統一した。形式、選択パッケージ、ビルド記録、アトミックな置換は変えていない。別の代表プロファイルでは、hidden lock の書き込み区間が同じツリーで 9.4 → 5.9 ms だった。
- **読み込み:** ビルド記録の復元では、既存の nojson で文書全体を検証し、`tnpmBuilds` だけを所有する `Value` に変換する。大きな `packages` オブジェクトをこの用途のために別途構築しない。インストール状態を判定するスキャンや、mtime・symlink のチェックはそのまま。

主な処理の境界は、resolver のロック再利用 / メタデータ取得（`src/install/resolver.rs`、`src/install/resolver/pipeline.rs`）、registry の HTTP / packument キャッシュ（`src/registry/mod.rs`）、tarball のダウンロード・整合性検証・展開（`src/install/store.rs`）、ツリー検証・配置・bin リンク（`src/install/tree.rs`、`src/install/isolated.rs`）。今回は no-op でも発生する JSON の余分な処理だけを変更し、他のフェーズの高速化は主張しない。

## 計測結果

Linux x86_64 / Intel Xeon / Rust 1.100.1 / Node 24.22.3。比較元は `2f90028`。いずれも同じ既定 release プロファイルの別バイナリ。単位はプロセスの wall-clock ms。中央値は runner の p50 定義に従う。

| 合成グラフ / offline no-op | 変更前 p50 | 変更後 p50 | 短縮 |
| --- | ---: | ---: | ---: |
| 100 パッケージ | 7.48 | 7.42 | 0.8% |
| 1,000 パッケージ | 41.01 | 39.54 | 3.6% |
| 5,000 パッケージ | 183.32 | 177.69 | 3.1% |

各 31 サンプル、事前に 2 ウォームアップ、実行順を交互にした。[全サンプル](hidden-lock-graph.json)。同じベースライン同士で比べた p50 の差は 0.3–0.9%。段階別の 21 サンプル比較では、書き込みのみで 5,000 パッケージの p50 が 184.59 → 179.21 ms、さらに読み込みを変更すると独立の比較で 183.10 → 180.52 ms だった。後者の 5,000 パッケージでは外れ値を含む平均が 204.87 → 207.05 ms と逆方向に動いたため、平均やテールの改善は主張しない。小規模の差も誤差と区別しにくい。

| 実パッケージ / p50 (ms) | cold 前 → 後 | warm 前 → 後 | no-op 前 → 後 |
| --- | ---: | ---: | ---: |
| Hono (1 パッケージ) | 160.70 → 160.16 | 21.75 → 21.59 | 7.91 → 7.81 |
| Vite + React (66 パッケージ) | 328.10 → 328.58 | 32.18 → 32.87 | 12.42 → 12.07 |

cold は各 7 サンプル、warm / no-op は各 17 サンプル。2 回ウォームアップし、実行順を交互にした。[全サンプル](hidden-lock-real.json)。Vite + React の warm rebuild は別の試行では逆方向に動いた。cold や warm rebuild が一貫して速くなったとは判断していない。

## 再現手順

リポジトリのルートで比較元と変更後をそれぞれ `cargo build --release --locked` し、比較元の `target/release/tnpm` は上書き前に別名で保存する。

```sh
node benchmarks/graph.mjs --before=/path/to/baseline --after=target/release/tnpm \
  --mode=noop --samples=31 --output=hidden-lock-graph.json
node benchmarks/install-compare.mjs --before=/path/to/baseline --after=target/release/tnpm \
  --output=hidden-lock-real.json
```

合成グラフはディスク上に生成済みの依存を持つ完全オフラインの測定で、パッケージのダウンロードや展開はない。実パッケージ比較では Hono と Vite + React + TypeScript の直接依存のバージョンを指定し、両バイナリに同じ解決済み lock を渡す（推移的な依存は実行時点のレジストリに依存する）。cold は lock を保持して `node_modules` と tnpm キャッシュを消去するため npm への通信を含むが、初回の依存解決は含まない。warm は `node_modules` のみを消去、no-op はそのまま、いずれも `--offline`。スクリプトは全条件で無効、OS のキャッシュは warm、HOME を分離、サンプルの外れ値除去なし。実パッケージ比較では取得準備・削除・lock と実パッケージの照合は計測外。

## 参考資料と採否

| 資料 | 今回の判断 |
| --- | --- |
| [Rust のニッチ最適化](https://zenn.dev/fast/articles/4c418720d3ab1d) | `size_of` で表現を確認する発想は型の密な配列に有効。今回は値のサイズよりも、不要な値を作らないことを優先し、型や ABI は変えていない。 |
| [Full 2026 Rust optimization guide (Reddit)](https://www.reddit.com/r/playrust/comments/1qjutpx/full_2026_rust_optimization_guide_for_all_levels/?tl=ja) | 投稿本文を取得できなかったため、根拠には使用していない。 |
| [Rust で始める局所探索による組合せ最適化](https://qiita.com/lucidfrontier45/items/455a2a1a306447e92866) | 探索空間・目的関数の設計の参考。依存解決にはバージョン制約と既存の決定性があるため、探索ルールは変更しなかった。 |
| [速い Rust コードを書きたい](https://tayu0110.hatenablog.com/entry/2024/11/02/033057) | 小手先の変更より、まず計測して無駄な処理を省く。unsafe、SIMD、ハッシャー交換は試していない。 |
| [言語に依存しない高速化 (Findy)](https://findy-code.io/media/articles/modoku-yusuktan-202611) | 同じ結果でもメモリの走査・アクセス回数で差が出る。JSON データを複製してから走査する代わりに、元のデータを直接走査した。 |
| [プロファイリングから始める Rust 高速化入門](https://techblog.adacotech.co.jp/entry/2026/05/01/175559) | フェーズ計測 → 不要な仕事を削除 → 同条件で比較、の順を採用。PCA 固有の対称性・ブロック化や並列化は適用していない。 |

allocator は既に mimalloc。LTO、codegen-units、panic 設定の変更は、今回のボトルネックと切り分けができ、配布する全プラットフォームにも影響するため対象外とした。
