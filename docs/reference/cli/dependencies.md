# Dependency operations

For declaring dependencies, see [package.json](../package-json.md); for how installation works, see [Installation and the lockfile](../../install-and-lockfile.md).

## `install` / `i` / `add` {#install}

```sh
tnpm install
tnpm add react
tnpm add typescript -D
tnpm add react@19.0.0 -E
tnpm add jsr:@luca/cases
tnpm install --node-linker=hoisted
```

| Option | Description |
| --- | --- |
| `-D` / `--save-dev` | Add to `devDependencies` |
| `-O` / `--save-optional` | Add to `optionalDependencies` |
| `-P` / `--save-prod` | Add to `dependencies` |
| `-E` / `--save-exact` | Save the exact version |
| `--no-save` | Do not modify `package.json` or the lockfile |
| `--package-lock-only` | Update only `tnpm-lock.json` |
| `--omit=dev,optional,peer` | Skip the listed dependency types |
| `--production` | Do not install dev dependencies |
| `--ignore-scripts` | Do not run scripts |
| `--offline` | Use only the cache |
| `--no-cache` | Do not use the cache |
| `--node-linker=isolated\|hoisted` | Set the install layout |
| `--trust NAME` | Allow dependency scripts |
| `-w NAME` / `--workspace NAME` | Target a specific workspace |

## `ci`

```sh
tnpm ci
tnpm ci --ignore-scripts
tnpm ci --omit=dev
```

Clean-installs according to `tnpm-lock.json`. If `package.json` and the lockfile disagree, it fails before changing `node_modules`. A lockfile is required; package names and `--package-lock-only` are not accepted.

## `uninstall` / `remove` / `rm` {#uninstall}

```sh
tnpm uninstall react
tnpm rm eslint -w web
```

Removes dependency declarations and cleans up dependencies that are no longer needed. Use `-w` to select a workspace.

## `update` {#update}

```sh
tnpm update
tnpm update react
tnpm update --latest
tnpm update astro --latest --save-exact
```

- A normal `update` stays within the version ranges in `package.json`.
- `--latest` updates to the newest version beyond those ranges and rewrites the version in `package.json`.
- You can update only the packages you name.

Test your application after updating.

## `outdated`

```sh
tnpm outdated
tnpm outdated react --json
tnpm outdated --plain
```

Shows each direct dependency's current version, latest within range (wanted), and latest version overall. Returns exit code 1 if updates are available. Dependencies that are not from a registry, such as `file:`, Git, and workspaces, are not shown.

## `prune`

```sh
tnpm prune
tnpm prune --omit=dev
tnpm prune --all
```

Removes unneeded dependencies from `node_modules`. `--all` removes all of `node_modules`. `package.json`, the lockfile, and the cache are not deleted.

## Global

```sh
tnpm install -g typescript
tnpm ls -g
tnpm update -g typescript
tnpm uninstall -g typescript
tnpm outdated -g
```

With `global`, `install` / `uninstall` / `update` / `outdated` / `ls` are available. Workspace selection cannot be combined with `-g`.
