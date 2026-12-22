# peerDependencies

既定で必須 peer の自動取得と検証を行い、バージョン不一致は警告して続行します。`--legacy-peer-deps` または `legacy-peer-deps=true` で peer 解決を無効にできます。これは Bun との完全な互換性を保証するものではありません。外部の npm / Arborist への委譲や追加依存はありません。

## 解決規則

次の peer 規則は peer 解決を有効にした場合に適用します。

- 必須 peer がなければ取得します。consumer 自身の `node_modules` には置かず、consumer の親または祖先から見える場所に配置します。
- 同じ peer set を共有する consumer の範囲をすべて満たすバージョン・配置を優先して探索します。両立できなければ、strict でない限り既存 peer のバージョン不一致を警告して続行します。
- root の宣言は先に予約し、自動取得した peer が後続の直接依存を置き換えないようにします。peer の依存元パッケージ自体も、宣言範囲内の別バージョンを候補にできます。
- 祖先への巻き上げで衝突する推移依存は、peer set とともに適切な親の下に分離します。peer を宣言するパッケージの下に同じ peer を隠す配置は許可しません。通常依存を巻き上げると既存の peer を壊す場合や、optional peer を有効化して範囲外になる場合も、その依存元の下に分離します。
- 通常依存の巻き上げでも、既に解決済みの依存が異なるバージョンで隠れないよう配置します。これは `--legacy-peer-deps` でも適用します。
- peer 同士の循環も同じインスタンスを再利用します。スコープ付きの名前も通常の名前と同じ規則です。
- `peerDependenciesMeta[name].optional = true` は自動取得しません。ただし他の依存によって見えるようになった場合は範囲を検証します。後からの巻き上げによって optional peer が有効になる場合も再検査します。
- peer を無視しないかぎり、`ci` は既存 lockfile の peer の位置・必須 peer の存在を検証してから `node_modules` を削除します。バージョン不一致は警告、strict モードでは削除前にエラーにします。
- `ls --all` も peer を親から解決し、consumer の下に隠された peer を有効な peer とみなしません。

## 競合ポリシー

| 設定 | 動作 |
| --- | --- |
| `--legacy-peer-deps` | peer の自動取得・範囲検証を無効にします。 |
| 既定 / `--no-legacy-peer-deps` | peer を解決し、不一致を警告します。必須 peer の欠落や不正な配置はエラーです。 |
| `--strict-peer-deps` | peer 解決を有効にし、バージョン不一致も `ERESOLVE` にします。 |
| `--force` / `-f` | strict モードでも peer のバージョン不一致を警告だけにします。存在しない必須パッケージを成功扱いにはしません。 |
| `--omit=peer` | peer 解決が有効な場合、解決と lockfile への記録は実施し、peer 専用のパッケージだけディスクへの配置から除外します。 |

`strict-peer-deps`、`legacy-peer-deps`、`force` は `.npmrc` / `npm_config_*` でも設定できます。明示的な CLI の legacy 指定は設定に優先します。`--strict-peer-deps` も明示的な legacy 指定がない限り peer 解決を有効にします。lockfile を作ったときと `ci` で、解決に関わる設定を揃えてください。

たとえば consumer の peer 条件が `astro@^4.0.0` でも、プロジェクトが Astro 7 を使用していれば既定では警告して続行します。通常の dependencies の `^4.0.0` が 7 を含むようになるわけではありません。通常依存を宣言範囲を越えて更新する場合は `update --latest` を使います。

`update --latest` でも peer の不一致は既定で警告し、`--strict-peer-deps` ではエラーにします。成功しても実行時の API 互換性は保証しません。解決失敗時は `--latest` で準備した宣言も含め、プロジェクトの manifest / lockfile / node_modules を変更しません。

この既定ポリシーは tnpm の意図的な選択です。npm などと完全に同じではありません。`ls --all` は診断用コマンドなので、不一致を引き続き `invalid` として報告します。

## lockfile と実装

- `peerDependencies` / `peerDependenciesMeta` を `tnpm-lock.json` に保存します。
- 到達経路から `peer` / `dev` / `optional` / `devOptional` を計算します。peer と通常依存の両方から使われるものを peer 専用と誤分類しません。
- peer のない解決は並列の通常経路を使用します。peer set の解決ではネットワーク取得を探索から切り離し、候補メタデータを実行内で共有・並列取得します。
- 既存の有効な lockfile は再探索せず利用します。完全な解決前に manifest やインストール済みツリーを書き換えません。
- 異常なグラフによる暴走を防ぐため、50,000 パッケージ・128階層・各探索につき200,000ステップの上限があります。peer 解決を有効にした非 strict モードでは不一致のない解を最大20,000ステップかつ128回のバックトラックまで優先し、見つからなければ警告付きで不一致を許容する探索を別の予算で始めます。そのため互換な解が存在しても警告付きの解が選ばれる場合があります。strict モードは不一致を許容しません。

## 検証と境界

ローカルレジストリを使った結合テストで、必須自動取得、optional の未取得と存在時競合、共有範囲の再探索、異なる peer set の分離、consumer のバージョン再選択、循環、スコープ、競合ポリシー、ci の事前検証、omit、offline 再構築を確認しています。npm の lockfile は読み込みません。

```sh
cargo test
```

これは npm の非公開 Arborist アルゴリズムをそのまま移植したものではありません。同じ制約を満たす複数の解があるとき、npm と同じバージョン・物理配置になる保証はありません。workspace / file / Git / HTTP(S) tarball URL ソースも共通の peer 解決を使用します。[依存ソースの仕様と制限](dependency-sources.md)。
