# Installation

tnpm distributes executables via GitHub Releases. The installer downloads the latest stable release and installs it. Node.js is not required to install tnpm itself.

## Windows (PowerShell, x64)

```powershell
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

Installs to `%LOCALAPPDATA%\Programs\tnpm` and adds it to the user `PATH`. Administrator rights are not needed. In a terminal that is already open, open a new terminal or restart PowerShell.

## Linux / macOS

```sh
curl -fsSL https://raw.githubusercontent.com/taisan11/tnpm/main/install.sh | sh
```

Installs to `~/.local/bin/tnpm`. If `~/.local/bin` is not on your PATH, add it to your shell configuration.

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Supported platforms are Linux (x86_64 / ARM64, glibc), macOS (Apple Silicon), and Windows (x64). Intel Macs are not supported.

## Changing the install location

You can change the install location with the `TNPM_INSTALL_DIR` environment variable.

Linux / macOS:

```sh
TNPM_INSTALL_DIR="$HOME/bin" sh install.sh
```

PowerShell:

```powershell
$env:TNPM_INSTALL_DIR = Join-Path $HOME 'bin'
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

On Linux / macOS, configure PATH separately.

## Manual installation and updates

Download the executable for your platform from [Releases](https://github.com/taisan11/tnpm/releases) and place it in a directory on your PATH as `tnpm` (`tnpm.exe` on Windows).

You can update an installed tnpm with:

```sh
tnpm upgrade
```

## Building from source

Requires a Rust 2024 edition toolchain.

```sh
git clone https://github.com/taisan11/tnpm.git
cd tnpm
cargo build --release
```

See [Development and verification](development.md) for details.
