# Getting started

tnpm is an npm-compatible package manager written in Rust, focused on speed and simplicity.

## Installation

Linux / macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/taisan11/tnpm/main/install.sh | sh
```

Windows (PowerShell, x64):

```powershell
irm https://raw.githubusercontent.com/taisan11/tnpm/main/install.ps1 | iex
```

The installer downloads the latest stable release and installs it. See [Installation](installation.md) for details.

## Quick start

```sh
tnpm init -y                 # create package.json
tnpm install                 # install dependencies
tnpm add react               # add a dependency
tnpm add jsr:@luca/cases     # add a JSR package
tnpm add typescript -D       # add a dev dependency
tnpm run build               # run a script
tnpm x tsc --version         # run a local command
tnpm outdated                # show updatable dependencies
tnpm update                  # update dependencies
```

A name that is not a built-in command, such as `tnpm build`, runs the script of the same name in `package.json`. If no script exists, it runs the command of the same name in `node_modules/.bin`. To run a script that shares a name with a built-in command, use `run`, as in `tnpm run install`.

## Default behavior

- **Lockfile**: reads and writes `tnpm-lock.json`. npm's `package-lock.json` is not used.
- **Layout**: by default, dependencies are installed so that the project sees only the dependencies it needs (`isolated`). You can choose the traditional hoisted layout with `tnpm install --node-linker=hoisted`.
- **Dependency scripts**: install scripts of dependency packages run only for packages you trust. See [Security and diagnostics](security-and-diagnostics.md) for details.
- **New versions**: versions published less than 12 hours ago are not used by default. You can disable this with `minimum-release-age=0`.

## Next steps

- [Installation](installation.md)
- [Commands](reference/cli/index.md) / [CLI reference](cli.md)
- [package.json](reference/package-json.md) / [.npmrc](reference/npmrc.md)
- [Workspaces and dependency sources](dependency-sources.md)
- [Auth and publishing](publishing.md)
- [Runner](runner.md) / [TypeScript toolchain](toolchain.md)
- [Compatibility and limitations](compatibility.md)
