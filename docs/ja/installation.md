# インストール

tnpm は GitHub Releases で実行ファイルを配布しています。インストーラーは最新の安定版を取得し、配置します。tnpm 自体のインストールに Node.js は不要です。

## Windows（PowerShell、x64）

```powershell
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

`%LOCALAPPDATA%\Programs\tnpm` にインストールし、ユーザーの `PATH` に追加します。管理者権限は不要です。すでに開いているターミナルでは、新しいターミナルを開くか PowerShell を再起動してください。

## Linux / macOS

```sh
curl -fsSL https://raw.githubusercontent.com/taisan11/tnpm/main/install.sh | sh
```

`~/.local/bin/tnpm` にインストールします。`~/.local/bin` に PATH が通っていない場合は、シェルの設定に追加してください。

```sh
export PATH="$HOME/.local/bin:$PATH"
```

対応環境は Linux（x86_64 / ARM64、glibc）、macOS（Apple Silicon）、Windows（x64）です。Intel Mac には対応していません。

## インストール先を変える

環境変数 `TNPM_INSTALL_DIR` でインストール先を変更できます。

Linux / macOS:

```sh
TNPM_INSTALL_DIR="$HOME/bin" sh install.sh
```

PowerShell:

```powershell
$env:TNPM_INSTALL_DIR = Join-Path $HOME 'bin'
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

Linux / macOS では PATH の設定を別途行ってください。

## 手動インストール・更新

[Releases](https://github.com/taisan11/tnpm/releases) から環境に合う実行ファイルを取得し、`tnpm`（Windows は `tnpm.exe`）として PATH の通った場所に置きます。

インストール済みの tnpm は次のコマンドで更新できます。

```sh
tnpm upgrade
```

## ソースからビルド

Rust 2024 edition 対応のツールチェーンが必要です。

```sh
git clone https://github.com/taisan11/tnpm.git
cd tnpm
cargo build --release
```

詳しくは [開発と検証](development.md) を参照してください。
