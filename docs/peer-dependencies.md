# peerDependencies

tnpm automatically resolves `peerDependencies` by default. This mechanism handles packages that must be used together, such as a plugin and its host.

## Default behavior

- Missing required peers are fetched automatically.
- When multiple packages need the same peer, a common version is used when possible.
- Version mismatches produce a warning and continue. Installation does not fail.
- `"optional": true` in `peerDependenciesMeta` is not fetched automatically. Its version is only checked if it is present as another dependency.

## Options

| Option | Behavior |
| --- | --- |
| (default) | Resolves peers automatically and warns on version mismatches |
| `--strict-peer-deps` | Treats version mismatches as errors |
| `--legacy-peer-deps` | Disables automatic peer resolution and checking |
| `--force` | Makes version mismatches only warnings even with `--strict-peer-deps` |
| `--omit=peer` | Resolves and records peers but does not place them on disk |

`strict-peer-deps` / `legacy-peer-deps` / `force` can also be set in `.npmrc`.

Run `tnpm ci` with the same settings used to create the lockfile. Projects that used `--legacy-peer-deps` need the same flag for `ci`.

## Examples

```sh
tnpm install --strict-peer-deps
tnpm install --legacy-peer-deps
tnpm ci --legacy-peer-deps
```

`tnpm ls --all` shows dependencies that do not satisfy peer requirements as `invalid`.
