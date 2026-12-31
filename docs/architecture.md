# How tnpm works

tnpm is a package manager that runs as a single executable. This page gives a brief overview of how it works for users.

## Lockfile

Install results are saved in `tnpm-lock.json`. The next `tnpm install` or `tnpm ci` reproduces the same dependencies from this file. Commit `package.json` and `tnpm-lock.json` together.

## Layout

- **isolated (default)**: each package has only the dependencies it needs, and only direct dependencies are visible at the project root. Dependency files are shared with the shared store, so editing files inside `node_modules` directly may affect other projects.
- **hoisted**: a hoisted layout closer to traditional npm. Select it with `node-linker=hoisted`.

The shared store is at `~/.tnpm/cache` by default. You can change it with `store-dir`. With the isolated layout, the shared store and the project must be on the same disk.

## Install flow

1. Read dependencies from `package.json` and workspaces.
2. Resolve versions from the registry or local sources and update `tnpm-lock.json`.
3. Take the needed packages from the cache, or fetch and unpack them.
4. Build `node_modules` and run permitted build scripts.

From the second install onward, the cache and lockfile are reused so only the necessary work is done.

## Security

- Only install scripts of trusted dependency packages run.
- Versions published less than 12 hours ago are not used by default.
- Installs are checked against known malware information.
- `tnpm verify` checks for file tampering after install.

See [Security and diagnostics](security-and-diagnostics.md) for details.

## Cache

Registry information and unpacked packages are stored in `~/.tnpm/cache`. Use `tnpm cache` to check usage and `tnpm cache rm` to clear it. `--no-cache` fetches without using the cache, and `--offline` works from the cache without connecting to the network.
