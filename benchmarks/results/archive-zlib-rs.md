# gzip 展開: miniz_oxide → zlib-rs

`TNPM_PROFILE=1` で公開 npm の TypeScript 5.9.3（gzip 4.38 MB）と Lodash 4.17.21（0.32 MB）を調べた。アーカイブを準備時に取得し、計測中は loopback で配信した。最初の試行で TypeScript の streamed archive 区間は p50 69.54 → 55.13 ms、locked の materialize の prepare 区間は 120.99 → 110.17 ms。これらの区間にはダウンロードやファイル I/O も含むため、展開器単体の時間ではない。この環境では `perf_event_paranoid=4` により `perf` を使えず、上記の組み込み計測で切り分けた。

flate2 で既に lockfile にある Rust 製の `zlib-rs` バックエンドを有効にした。tarball のストリーミング / バッファ経路と、同じ flate2 を使う HTTP の gzip / deflate に適用される。tnpm の整合性検証、パスやリンクの拒否、一時ディレクトリからのキャッシュ公開は変更していない。今回は [計測でボトルネックを特定してから変更する手順](https://techblog.adacotech.co.jp/entry/2026/05/01/175559) を使い、展開処理を自前で書き換えず、同一条件でバックエンドを比較した。

| install p50 (ms) | 1 回目 前 → 後 | 2 回目 前 → 後 |
| --- | ---: | ---: |
| cold / lock なし、streamed prefetch | 99.43 → 82.46 (−17.1%) | 99.21 → 91.28 (−8.0%) |
| cold / lock あり、buffered | 130.74 → 120.83 (−7.6%) | 133.53 → 120.84 (−9.5%) |
| warm / lock あり、展開済みキャッシュ | 18.83 → 19.41 | 21.64 → 21.73 |

Linux x86_64、Intel Xeon、Rust 1.100.1、Node 24.22.3。比較元は `2f90028`、両方 `cargo build --release --locked`。実行ファイルのサイズは 19,751,728 → 19,838,816 バイト（+0.44%）。warm での改善は確認できなかった。[wall-clock 全サンプル](archive-zlib-rs.json)。

```sh
node benchmarks/archive.mjs --before=/path/to/baseline --after=target/release/tnpm \
  --samples=21 --output=archive-report.json
```

各 21 サンプル・2 回ウォームアップ、別の HOME、実行順を交互。cold では tnpm キャッシュと `node_modules` を消し、lock なしの条件だけ lockfile も消す。warm は `node_modules` のみ消して `--offline`。全条件で `--ignore-scripts`。取得準備・削除・検証は計測外。各回で HTTP 回数、インストールされたバージョン、同じ lockfile を検証する。OS のファイルキャッシュは warm。公開 npm の通信レイテンシを含む改善率ではない。

上表はレジストリメタデータのキャッシュ書き込みを許可した初回の測定。現行のスクリプトは、Windows でレジストリキャッシュが一時 HOME の外になるため、実行ごとに別のメタデータ URL を使い、`Cache-Control: no-store` を返す。抽出済みキャッシュは引き続き一時 HOME に隔離する。
