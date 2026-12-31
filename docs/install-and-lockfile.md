# Installation and lockfile

## Lockfile

tnpm stores install results in `tnpm-lock.json`. It does not read or write npm's `package-lock.json`.

- `tnpm install`: installs dependencies to match `package.json` and updates `tnpm-lock.json`. If a compatible lockfile exists, its contents are reused.
- `tnpm ci`: performs a clean install according to `tnpm-lock.json`. If `package.json` and the lockfile do not match, it errors and leaves `node_modules` unchanged.
- `--package-lock-only`: updates only `tnpm-lock.json` without changing `node_modules`.
- `--no-save`: does not save `package.json` or the lockfile.

Keep `package.json` and `tnpm-lock.json` under version control together.

## Layout modes

The default is `node-linker=isolated`. Only direct project dependencies and dependencies declared by each package are linked, so undeclared packages cannot be imported. Dependency files are shared with the shared store via hardlinks.

Use `hoisted` if you want a layout closer to traditional npm.

```sh
tnpm install --node-linker=hoisted
```

Or set it in `.npmrc`.

```ini
node-linker=hoisted
```

The shared store location defaults to `~/.tnpm/cache`. To change it, specify an absolute path.

```ini
store-dir=/path/to/tnpm-store
```

::: warning Editing shared files
In the isolated layout, files in `node_modules` and the shared store are the same underlying files. Editing dependency files directly can affect installs in other projects. If you need to patch a dependency, consider a dedicated mechanism such as `pnpm patch`, or copy the dependency locally.
:::

## Speeding up installs

Identical packages reuse already-extracted contents. On later installs, unchanged packages are not extracted again. `ci` also uses the cache.

- To avoid fetching new versions, use `tnpm install --offline`. If required data is not in the cache, it errors.
- To fetch without using the cache, use `--no-cache`. It cannot be combined with `--offline`.
- Use `tnpm cache` to see cache usage and `tnpm cache rm` to remove it.

## Omitting development and optional dependencies

```sh
tnpm install --omit=dev
tnpm install --omit=optional
tnpm install --omit=dev,optional,peer
tnpm install --production
tnpm ci --omit=dev
```

`--omit` does not place the specified dependency types in `node_modules`. They are not removed from the lockfile.

## Platforms and engines

Dependencies whose `os` / `cpu` / `libc` do not match the current environment abort the install if required, or are skipped if in `optionalDependencies`. Mismatched `engines` produce warnings. `--engine-strict` turns them into errors.

## Global installation

```sh
tnpm install -g typescript
tnpm update -g typescript
tnpm uninstall -g typescript
tnpm ls -g
```

The default install location is `~/.local` on Unix and `%LOCALAPPDATA%\Programs\tnpm` on Windows. Administrator privileges are not required. It can be changed with the `prefix` setting.

## Checking after installation

```sh
tnpm verify
tnpm audit
```

`verify` checks whether files changed after installation. `audit` checks dependencies for vulnerabilities.
