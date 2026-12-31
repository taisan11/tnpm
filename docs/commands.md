# Commands

An overview of common commands and behavior. See the [CLI reference](cli.md) for all options.

## Examples

```sh
tnpm init -y                     # create package.json
tnpm install                     # install dependencies
tnpm add react                   # add to dependencies
tnpm add react@19.0.0 -E         # add with an exact version
tnpm add typescript -D           # add to devDependencies
tnpm add jsr:@luca/cases         # add a JSR package
tnpm ci --ignore-scripts         # clean install from the lockfile
tnpm uninstall react             # remove a dependency (remove / rm work too)
tnpm outdated                    # show updatable dependencies
tnpm update                      # update within declared ranges
tnpm update --latest             # update to latest (also updates package.json)
tnpm prune                       # remove unnecessary dependencies
tnpm run build -- --watch        # run a script
tnpm exec --package=typescript -- tsc --version
tnpm create vite my-app --template react
tnpm ls --all                    # list dependencies
tnpm why react                   # show dependency paths
tnpm rebuild esbuild             # rebuild an installed dependency
tnpm audit                       # check for vulnerabilities
tnpm verify                      # check for tampering after install
tnpm view react version          # show registry information
tnpm get registry                # show configuration
tnpm login                       # log in
tnpm pack --dry-run              # inspect publish contents
tnpm publish --access public     # publish
tnpm cache                       # show cache usage
tnpm cache rm                    # clear the cache
tnpm upgrade                     # update tnpm itself
```

## Installing packages

- `tnpm install`: resolves and installs the dependencies in `package.json`. Reuses a compatible `tnpm-lock.json` if present.
- `tnpm add PACKAGE`: adds a dependency. Use `-D` / `-O` / `-E` to choose where it is saved or the version format.
- `tnpm ci`: performs a clean install exactly as in `tnpm-lock.json`. Requires a lockfile and does not accept packages to add.
- `tnpm uninstall PACKAGE`: removes a dependency and cleans up dependencies that are no longer needed.
- `tnpm update`: updates within the declared version ranges. `--latest` goes beyond the ranges to the latest version and rewrites `package.json`.
- `tnpm outdated`: shows direct dependencies that can be updated. Exits with code 1 if updates are available.
- `tnpm prune`: removes unnecessary dependencies. `--all` removes the entire `node_modules`.

See [Install and lockfile](install-and-lockfile.md) for details on installation.

## Running scripts and commands

- `tnpm run [SCRIPT]`: runs a script from `package.json`. With no arguments, lists scripts.
- `tnpm run build -- --watch`: passes everything after `--` to the script. `tnpm build --watch` works the same way.
- `tnpm run ./src/main.ts`: runs a JavaScript / TypeScript file directly.
- `tnpm x COMMAND`: runs a local command. If it is not found, fetches and runs the package.
- `tnpm create NAME`: fetches and runs `create-NAME` (for example, `tnpm create vite my-app`).
- `tnpm init [PATH]`: creates `package.json` without network access.

If a script does not exist, runs the command of the same name in `node_modules/.bin`. `--if-present` avoids an error when neither exists.

## Workspaces

```sh
tnpm install
tnpm add typescript -D -w my-package
tnpm run -w my-package build
tnpm run --workspaces --if-present test
tnpm run --workspaces --parallel build
tnpm run --workspaces --topological build
tnpm run -r --filter "my-package..." build
```

Use `-w` to select a workspace and `--workspaces` to target all workspaces. `--filter` / `-F` narrows by name, glob, or dependency relationships. Use `--parallel` or `--concurrency N` for parallel runs, and `--topological` to run dependencies first.

See [Workspaces and dependency sources](dependency-sources.md) for details.

## Inspection and management

- `tnpm ls`: lists installed dependencies. `--all` includes transitive dependencies, and `--depth=N` sets the depth.
- `tnpm view PACKAGE [FIELD...]`: shows registry information. Use `--json` for JSON output, `--no-cache` to fetch fresh data.
- `tnpm why PACKAGE`: shows the path from the root explaining why a package is needed (`explain` is the same).
- `tnpm audit`: checks for vulnerabilities. `--audit-level` sets the severity that causes failure.
- `tnpm verify`: checks for file tampering after install and shared cache corruption.
- `tnpm rebuild`: reruns build scripts of installed dependencies. Use `--trust NAME` to add permission.
- `tnpm fund`: shows funding URLs.
- `tnpm get KEY...`: shows effective configuration without exposing credentials.
- `tnpm cache [rm]`: shows cache usage or removes it.
- `tnpm version [RELEASE]`: shows or updates the version.
- `tnpm alias create|delete`: adds or removes an alias for the `npm` command.
- `tnpm upgrade`: updates tnpm itself to the latest stable release.

## Auth and publishing

```sh
tnpm login
tnpm whoami
tnpm logout
tnpm pack --dry-run
tnpm publish
tnpm dist-tag ls @team/widget
tnpm dist-tag add @team/widget@1.2.3 next
tnpm dist-tag rm @team/widget next
```

See [Auth and publishing](publishing.md) for details.

## Global installs

```sh
tnpm install -g typescript
tnpm ls -g
tnpm update -g typescript
tnpm uninstall -g typescript
```

`-g` works with install, uninstall, update, outdated, and ls. Administrator rights are not needed.

## Exit codes

`0` on success and `1` on error. `outdated` returns `1` when updates are available. Commands run via `run` and similar inherit their exit code.
