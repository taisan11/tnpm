---
layout: home

hero:
  name: tnpm
  text: 高速でシンプルなパッケージ管理
  tagline: Rust 製の npm 互換パッケージマネージャー
  actions:
    - theme: brand
      text: はじめる
      link: /ja/getting-started
    - theme: alt
      text: コマンドを調べる
      link: /ja/reference/cli/
    - theme: alt
      text: GitHub
      link: https://github.com/taisan11/tnpm

features:
  - title: すぐに使える npm コマンド
    details: install・ci・add・run・exec・outdated・update・publish など、日常の操作に対応しています。
    link: /ja/reference/cli/
    linkText: コマンドリファレンス
  - title: 高速なインストール
    details: 並列取得と共有キャッシュで、繰り返しのインストールを短時間で終えます。
    link: /ja/installation
    linkText: インストール
  - title: workspaces と依存ソース
    details: "workspaces、ローカル依存、Git 依存、JSR、npm: エイリアス、overrides に対応しています。"
    link: /ja/dependency-sources
    linkText: 詳しく見る
  - title: 安心して使える既定設定
    details: 依存スクリプトは許可したものだけ実行し、新しいリリースは既定で 12 時間待機します。
    link: /ja/security-and-diagnostics
    linkText: セキュリティ設定
  - title: JS / TS を直接実行
    details: Node.js または Bun でファイルを直接実行でき、JSR・npm・URL import にも対応します。
    link: /ja/runner
    linkText: ランナー
  - title: 公開とバージョン管理
    details: login・pack・publish・dist-tag と、バージョン更新・キャッシュ管理を用意しています。
    link: /ja/publishing
    linkText: 認証と公開
---

## クイックスタート

```sh
tnpm init -y
tnpm add react
tnpm add typescript -D
tnpm run build
```

tnpm は独自の `tnpm-lock.json` を使い、npm の `package-lock.json` は読み書きしません。既定では依存を分離配置するため、意図しない依存は見えません。導入前に [対応範囲と制限](/ja/compatibility) を確認してください。

## 目的から探す

- **使い始める** → [はじめに](/ja/getting-started)、[インストール](/ja/installation)
- **コマンドを調べる** → [コマンド一覧](/ja/reference/cli/)、[CLI リファレンス](/ja/cli)
- **設定する** → [package.json](/ja/reference/package-json)、[.npmrc](/ja/reference/npmrc)
- **チーム開発** → [workspaces と依存ソース](/ja/dependency-sources)、[認証と公開](/ja/publishing)
- **安全性を確認する** → [セキュリティと診断](/ja/security-and-diagnostics)
- **npm との違い** → [対応範囲と制限](/ja/compatibility)
- **全ページ** → [ドキュメント一覧](/ja/README)
