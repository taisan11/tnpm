# Compatibility and limitations

tnpm is not a complete replacement for npm. Check the following differences before adopting it.

## Main differences from npm

- The lockfile is `tnpm-lock.json`. npm's `package-lock.json` is not read or written.
- The default layout is `node-linker=isolated`. You can choose the traditional hoisted layout with `--node-linker=hoisted` or `node-linker=hoisted` in `.npmrc`.
- Dependency install scripts are allowlisted by default. See [Security and diagnostics](security-and-diagnostics.md) for details.
- Newly published versions are used only after waiting 12 hours by default (`minimum-release-age=720`).
- `engines.npm` is not treated as the tnpm version.

## Supported features

- Installing, removing, and updating dependencies, `ci`, `outdated`, `prune`
- `npm:` aliases, `jsr:` packages, `file:` directories / tarballs, HTTP(S) tarballs, Git dependencies
- `peerDependencies` and `peerDependenciesMeta` (resolved automatically by default)
- Workspaces (`package.json`, `pnpm-workspace.yaml`, `tnpm-workspace.yaml`) and `--filter`
- Root `overrides` and `trustedDependencies`
- Platform checks via `os` / `cpu` / `libc` and `engines` checks
- `run`, `exec`, `create`, `init`, and script pre / post hooks
- Direct execution of JavaScript / TypeScript and HTTP(S) / `jsr:` / `npm:` imports
- `login` / `logout` / `whoami`, `pack` / `publish` / `dist-tag`
- Global installs (install / uninstall / update / outdated / ls)
- `audit`, `verify`, `why` / `explain`, `rebuild`, `cache`, `version`, `alias`, `upgrade`

## Unsupported features and limitations

- No `unpublish`, `deprecate`, or `owner` / `access` / `token` management.
- Provenance and OIDC trusted publishing are not supported.
- `pack` / `publish` support local directories only. Bundled dependencies cannot be packed, and workspaces cannot be published together.
- There is no `audit fix`. Audit findings are not fixed automatically.
- There is no `npm config set` / `npm config edit`. Edit the config files directly.
- Git dependencies do not support submodules or `file:` dependencies inside the repository.
- Workspace links on Windows require permission to create symlinks (such as Developer Mode).
- With `node-linker=isolated`, the shared store and the project must be on the same disk / volume.
- `fund` only shows URLs and does not open a browser.

See the individual guides for more details.

## Related pages

- [Install and lockfile](install-and-lockfile.md)
- [Workspaces and dependency sources](dependency-sources.md)
- [Security and diagnostics](security-and-diagnostics.md)
- [Runner](runner.md)
