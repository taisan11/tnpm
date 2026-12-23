# プロジェクト構成

tnpm は単一の Rust バイナリです。CLI の互換性を保ちながら、コマンドの表示・操作と共通のパッケージ管理処理を分けています。ベンチマーク用の Node.js 依存は Rust 本体から独立しています。

```text
src/
  main.rs                  終了コード・エラーチェーン・最終行のビルド情報
  app.rs                   作業ディレクトリ・設定・runtime の準備とコマンド振り分け
  cli.rs                   引数とオプション
  config.rs                npmrc・環境変数・CLI 設定の優先順位
  config/http.rs           共通のレジストリ選択・スコープ別認証・TLS 設定
  config/credentials.rs    user npmrc の秘密情報の atomic な保存・削除
  commands/
    mod.rs                 利用者向けコマンドのモジュール定義
    alias.rs               tnpm が所有するシェル設定ブロックの作成・削除
    auth.rs                login / adduser / logout / whoami
    publish.rs             pack / publish / dist-tag と公開メタデータ
    publish/pack.rs         ファイル選択・決定的な tarball の生成
    registry.rs            認証・公開用の非キャッシュ通信、エラーの秘密情報除去
    cache.rs               グローバルキャッシュの容量集計・全削除
    init.rs                ローカル package.json の初期化
    packages.rs            ls / fund とインストール済み依存の参照
    explain.rs             why / explain、ロック済み依存の要求元と最短経路
    workspace_run.rs       workspace スクリプトの並列・依存順実行
    run.rs                 run コマンドと pre/post フック
    version.rs             version コマンド、ファイル更新・Git 操作
    upgrade.rs             公式リリースの取得・チェックサム検証・実行ファイル更新
    view.rs                view コマンド、フィールド選択
  install/
    mod.rs                 install / ci / update / uninstall / exec / outdated の制御
    update.rs              update --latest の取得・宣言更新とエイリアス維持
    report.rs              更新前後の差分と結果表示（表 / JSON）
    context.rs             実行単位の設定・HTTP client・メタデータのメモ化
    sources.rs             ローカル依存・workspace ソース・Git archive のコミット固定
    audit.rs               設定レジストリごとの Bulk Advisory 検査
    advisory.rs            OSV 既知マルウェア照合と Bun 互換スキャナーのブリッジ
    verify.rs              インストール fingerprint と共有ストア整合性検査
    trust.rs               組み込み + root + CLI の lifecycle 許可集合
    bundles.rs             bundled dependency の manifest・物理配置と archive 内パス
    overrides.rs           root overrides と論理祖先の条件伝播
    platform.rs            os / cpu / libc・Node.js engines の検証
    resolver.rs            通常依存のバージョン解決と物理配置
    resolver/peers.rs       peer set の配置・バージョン探索
    store.rs               tarball の取得・検証・安全な展開・展開済みキャッシュ
    isolated.rs            仮想ストアと宣言依存だけを公開する分離配置
    hardlinks.rs           ファイル内容別ストアへの保存とハードリンク配置
    junction.rs            管理者権限を使わない Windows ディレクトリ Junction
    tree.rs                node_modules の走査・配置・削除・bin・フック、prune
  registry/
    mod.rs                 メタデータ取得・再検証・バージョン選択
    cache.rs               v3 バイナリ形式・共有文字列プール・SemVer 索引
    http_cache.rs          HTTP キャッシュポリシー
    transport.rs           通信設定と計測時の切り替え
  lockfile.rs              lockfile の読み書き・パス・依存グラフの検証
  lockfile/graph.rs        借用した依存情報・整数 ID・SoA 配列による到達性・分類・peer 検査
  manifest.rs              package.json の読み込みと検証
  semver.rs                semver crate による解析・比較と npm 範囲・増分
  spec.rs                  パッケージ名とバージョン／タグ／範囲指定の解析
  jsr.rs                   jsr: 指定と公式 npm 互換名への変換
  runner/
    mod.rs                 直接ファイル実行用 Node プロセスと内部コマンドの起動
    oxc.rs                 JavaScript / TypeScript の変換・モジュール解決
    commonjs.rs            AST・意味解析に基づく ESM から CommonJS への変換
    loader.mjs             Node 同期モジュールフックとブリッジへの要求
    remote.rs              HTTP(S) ソース取得・検証・private cache と隔離パッケージ解決
    bridge.rs              Node 同期フック用の常駐ブリッジ（フレーム化 JSON、結果メモ化）
  toolchain.rs             package script の tsc shim と tsrs の展開・起動
  workspaces.rs            symlink を辿らない workspace 探索・選択、yaml / filter セレクタ
  time.rs                  RFC 3339 公開時刻の解析
  global.rs                ユーザー領域のグローバル配置・bin の所有管理
  util/mod.rs              共通ユーティリティのモジュール定義
  util/style/
    mod.rs                 colored による stdout / stderr 別の色制御
    table.rs               Unicode 表示幅に基づく表の整形
    progress.rs            stderr の段階別進捗表示
    view.rs                レジストリ情報の表示整形
  scripts.rs               共通のプロセス実行・フック・bin 探索
  fs.rs                    JSON・private キャッシュの atomic 保存と一意な識別子
  json.rs                  nojson を使う共通 JSON 表現
  profile.rs               任意の性能計測
build.rs                   ビルド時コミットの埋め込みと Git 変更の監視
tests/
  commands.rs              CLI 結合テストの実行入口（単一の Cargo test target）
  commands/                cache / config / install / peers / update / 表示などの機能別テスト
  support/mod.rs           一時プロジェクト・ローカル HTTP レジストリ・tarball fixture
benchmarks/
  *.mjs                    CLI 比較・install・graph・cache・通信の実行入口
  lib/                     fixture・ケース定義・subprocess 実行・統計の共通処理
  tests/                   ベンチ基盤の Node.js テスト（実測とは分離）
  results/                 過去の JSON 生データ・Markdown レポートと索引
docs/                      設計・仕様・開発手順
```

## 責務の境界

- `main` はプロセスの終了処理だけを担当し、`app` が初期化と振り分けを行います。
- `commands` は利用者向けの操作と表示を担当します。インストールに関係するコマンドは共通の処理手順が多いため、`install::run` にまとめています。
- `cache` はグローバルな `~/.tnpm/cache` と `~/.tnpm/exec` の保守なので、project 探索・npmrc 読み込み・async runtime の作成より前に分岐します。容量集計と削除は symlink を辿らず、他の `~/.tnpm` 内ファイルは対象外です。
- `install` 内の `resolver` は配置計画となる lockfile を生成し、`tree` が実際のファイルを変更します。`store` は取得・展開・キャッシュに限定し、manifest や lockfile の更新を担当しません。
- `registry` のキャッシュ実装と通信設定は内部モジュールです。他の機能は取得 API を使い、バイナリ形式に直接依存しません。
- `registry::Query` が全表示・フィールド指定・候補全件・最新1件を区別します。install の HTTP Accept は `application/vnd.npm.install-v1+json`、`view` は `application/json` です。表示用の情報が欠落しないよう、両形式のキャッシュキーは分離します。各形式内では全レスポンスを保持し、別の selector でも保存済みデータを使用します。offline install は従来の full metadata キャッシュも読み込めます。
- peer-free resolver は配置順を維持しながら、応答から発見した registry 依存のメタデータを最大32件まで先読みします。同じ packument の in-flight 取得は共有し、別 selector は先行取得後にローカルで解決します。workspace / overrides は投機的な依存発見を行いません。配置候補の integrity が確定すると、最大32件の tarball 取得・検証・展開済みキャッシュ登録を解決処理と重ねます。project のファイルや hook は変更せず、最終的な lockfile 検証と materialize は従来の経路です。先読みの失敗は materialize で改めて検証・報告し、optional の扱いを変えません。offline / 認証付き・no-cache / lock-only / dry-run / source・bundled 依存は tarball 先読みの対象外です。
- 64 KiB を超える registry 応答の JSON 解析・バイナリ索引化・一時 JSON tree の解放は blocking pool で実行し、HTTP の受信を止めないようにします。キャッシュの読み込みはファイルを開いてサイズを確認し、64 KiB 以下はその場で、超える場合は開いたファイルを blocking pool に渡して実行します。どちらも同じサイズ上限・checksum・形式検証を通ります。
- 大きな install-v1 応答から最新の一致バージョンだけを選ぶ場合は、既存の nojson で文書全体の JSON 構文を検証し、借用した token から dist-tags とバージョン名を調べ、選択したバージョンだけを owned tree に変換して resolver に返します。全バージョンを含む永続索引の作成・atomic なキャッシュ書き込みは同じ blocking task で続行します。別 selector は処理中の文書を共有して待ち、install が成功・失敗のどちらで終わっても終了前に残りの作業を待ちます。保留作業は最大64文書・入力合計64 MiBを目安に制限し、単独で上限を超える応答は1件だけ許可します。全メタデータや全一致バージョンが必要な問い合わせは従来の経路です。
- 既存 lockfile がない通常の registry 解決では、先読みした依存のバージョンが決まり次第、その tarball も先読みします。現在の依存階層のメタデータ完了を待ちません。既存 lockfile がある場合は固定バージョンを優先する従来の順序を維持します。先読みの成果物は検証済みキャッシュだけに保存し、配置・lockfile・hook の順序は変更しません。
- tarball の先読みは受信と private な一時ディレクトリへの展開を重ねます。展開側には最大8個・各64 KiB以下のチャンクを渡し、展開のパス・リンク・特殊ファイル検証は通常経路と共通です。応答全体の受信完了と compressed bytes の integrity 検証が済むまで `.complete` を作成せず、キャッシュや project へ公開しません。切断・検証・展開の失敗時は一時ディレクトリを破棄します。
- `lockfile` は npm 互換 JSON を保持し、`lockfile/graph` が走査用の読み取り専用スナップショットを作ります。依存名・範囲は元の JSON から借用し、依存先・オフセット・フラグを別々の連続配列に保存します。分類が終わって借用を解放してから JSON のフラグを更新します。物理配置を変更する resolver へ永続的な索引を持ち込まず、索引の無効化漏れを避けます。
- `manifest` / `semver` / `spec` / `fs` / `scripts` はコマンド実装に依存しません。共通処理を追加するときは、特定のコマンドを経由して呼び出さないようにします。
- `util/style` は色、表、進捗および `view` の人間向け出力の整形をまとめます。コマンドの実行やデータ取得は担当しません。
- 単一バイナリ内の実装なので、外部公開用のライブラリ API や Cargo workspace は設けていません。内部サブモジュール間の公開範囲は必要な範囲に限定します。

## 変更する場所の目安

| 変更内容 | 主な対象 |
| --- | --- |
| コマンド／オプションの追加 | `cli.rs`、`app.rs`、`commands/` または `install/mod.rs` |
| CLI の色・表・進捗・view の整形 | `util/style/` |
| 解決結果・巻き上げ・peer の不具合 | `install/resolver.rs`、`install/resolver/peers.rs`、`lockfile.rs` |
| tarball・integrity・展開済みキャッシュ | `install/store.rs` |
| no-op install・hidden lockfile・bin・フック | `install/tree.rs`、`scripts.rs` |
| HTTP の取得・再検証・キャッシュ形式 | `registry/` |
| 互換性や終了コードの確認 | `tests/commands/` と `tests/support/` |

検証コマンドとローカル通信の方針は [開発・検証](development.md) を参照してください。
