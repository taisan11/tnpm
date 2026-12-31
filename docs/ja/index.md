---
layout: home

hero:
  name: tnpm
  text: 高速でシンプルなパッケージ管理
  tagline: Rust 製 npm 互換パッケージマネージャーのガイドとリファレンス

features:
  - title: npm 互換の基本操作
    details: install・ci・run・exec・公開系コマンドと、対応するオプションを検索できます。
  - title: 設定ファイルのリファレンス
    details: package.json と .npmrc の項目や優先順位、例を公開しています。
  - title: 分離配置と共有ストア
    details: hoisted / isolated の仕組み、ファイルハードリンクと Windows Junction の制約を説明。
  - title: 実装を追える設計資料
    details: CLI、依存解決、レジストリ、lockfile、ランナーの責務を独立した章に整理。
---

## クイックスタート

```sh
tnpm init -y
tnpm add react
tnpm add typescript -D
tnpm run build
```
