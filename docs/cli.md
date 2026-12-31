# CLI reference

A list of commands and options. For usage examples, see [Commands](commands.md); for explanations by task, see the [command reference](reference/cli/index.md).

```text
tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]
```

With no arguments, or with `--help` / `-h`, displays help. `--version` / `-V` displays the tnpm version.

## Argument syntax

- Options can be written as `--registry URL` or `--registry=URL`.
- Boolean options accept values such as `--ignore-scripts=false`, and negated forms such as `--no-ignore-scripts` are also available.
- Configuration keys can be passed on the command line, as in `--@scope:registry=URL`.
- For `run` / `exec` / `create`, arguments after the target name are passed directly to the executed command. Place tnpm options before the target.
- Everything after `--` is passed as arguments to the executed command.

```sh
tnpm run --ignore-scripts build -- --watch
tnpm build --watch
tnpm exec --package=typescript -- tsc --version
tnpm create vite my-app --template react
tnpm ls --depth=1 --json
```

## Commands

| Command | Description |
| --- | --- |
| `install [PACKAGE...]` (`i` / `add`) | Install or add dependencies |
| `ci` (`ic` / `clean-install`) | Clean install from the lockfile |
| `uninstall PACKAGE...` (`remove` / `rm`) | Remove dependencies |
| `update [PACKAGE...]` (`u` / `up`) | Update dependencies |
| `outdated [PACKAGE...]` | Show dependencies with available updates |
| `prune` | Remove unnecessary dependencies |
| `ls [PACKAGE...]` (`list`) | Show installed dependencies |
| `explain QUERY...` (`why`) | Show dependency paths and reasons |
| `audit` | Check for vulnerabilities |
| `verify` | Check files for tampering |
| `rebuild [QUERY...]` (`rb`) | Re-run build scripts |
| `fund` | Show funding URLs |
| `run [SCRIPT] [ARGS...]` | Run a script or file |
| `exec [OPTIONS] [COMMAND] [ARGS...]` (`x`) | Execute a command |
| `create [OPTIONS] NAME [ARGS...]` | Run `create-NAME` |
| `init [PATH]` | Create `package.json` |
| `version [RELEASE]` | Show or update the version |
| `view [PACKAGE] [FIELD...]` (`v` / `info` / `show`) | Show registry information |
| `get [KEY...]` | Show configuration |
| `login` / `adduser` / `logout` / `whoami` | Authentication |
| `pack [DIRECTORY]` / `publish [DIRECTORY]` | Pack or publish |
| `dist-tag <ls\|add\|rm>` | Manage tags |
| `cache [rm]` | Show or delete the cache |
| `upgrade` | Update tnpm |
| `alias <create\|delete>` | Configure an `npm` alias |

## Common options

| Option | Description |
| --- | --- |
| `-h`, `--help` | Show help |
| `-V`, `--version` | Show the tnpm version |
| `--json` | Output results as JSON |
| `--registry URL` | Registry URL |
| `--userconfig PATH` | Location of the user `.npmrc` |
| `--globalconfig PATH` | Location of the global `.npmrc` |
| `--prefix PATH` | Project directory (or install destination with `-g`) |
| `--color[=auto\|always\|never]` / `--no-color` | Colored output |
| `--loglevel LEVEL` | Log level (`silent` / `error` / `warn` / `notice` / `http` / `info` / `verbose` / `silly`) |
| `--silent` / `--quiet` / `--verbose` | Aliases for log levels |
| `--no-progress` | Do not show progress |
| `--no-cache` | Do not use the cache |
| `--offline` | Do not access the network |
| `--package-import-method METHOD` | How packages are imported into a hoisted layout |

## Install and dependencies

| Option | Description |
| --- | --- |
| `-D`, `--save-dev` | Add to `devDependencies` |
| `-O`, `--save-optional` | Add to `optionalDependencies` |
| `-P`, `--save-prod` | Add to `dependencies` |
| `-E`, `--save-exact` | Pin the version |
| `--save-prefix PREFIX` | Prefix for saved versions (default `^`) |
| `--no-save` | Do not update `package.json` or the lockfile |
| `--package-lock-only` | Update only `tnpm-lock.json` |
| `--omit TYPES` | Omit `dev` / `optional` / `peer` / `prod` |
| `--include TYPES` | Cancel `--omit` or `--production` |
| `--no-optional` | Omit optional dependencies |
| `--only prod\|dev` | Install only production or development dependencies |
| `--production` | Do not install dev dependencies |
| `--ignore-scripts` | Do not run scripts |
| `--trust PACKAGE` | Allow dependency scripts |
| `--legacy-peer-deps` | Do not resolve peers automatically |
| `--strict-peer-deps` | Treat peer mismatches as errors |
| `-f`, `--force` | Turn peer mismatches into warnings even in strict mode |
| `--node-linker hoisted\|isolated` | Install layout |
| `--install-strategy hoisted\|nested\|shallow\|linked` | Alternative name for the layout |
| `--store-dir PATH` | Shared store location (absolute path) |
| `--minimum-release-age MINUTES` | Minutes before using new versions |
| `--advisory-check off\|on\|required` | Malware check setting |
| `--security-scanner PACKAGE` | Security scanner |
| `--build-sandbox` / `--no-build-sandbox` | Sandbox for builds |
| `--engine node\|bun` | Execution engine |
| `--engine-strict` | Treat `engines` mismatches as errors |
| `-g`, `--global` | Global install |
| `-a`, `--all` | All dependencies for `ls`; all of `node_modules` for `prune` |
| `--depth N` | Depth for `ls` |
| `--latest` | Update to the latest version with `update` |
| `--plain` | Show `outdated` without borders or colors |

## Execution and workspaces

| Option | Description |
| --- | --- |
| `--if-present` | Succeed even if the script is missing |
| `-w NAME` / `--workspace NAME` | Select a workspace |
| `--workspaces` / `-r` / `--recursive` | Select all workspaces |
| `--filter` / `-F SELECTOR` | Filter workspaces |
| `--parallel` | Run workspaces in parallel |
| `--concurrency N` | Set the concurrency limit |
| `--topological` | Run in dependency order |
| `-p`, `--package PACKAGE` | Package to use for `exec` / `create` |
| `-c`, `--call COMMAND` | Command to run for `exec` / `create` |
| `--preid ID` | Prerelease identifier for `version` |
| `--no-git-tag-version` | Skip Git operations for `version` |
| `--allow-same-version` | Allow updating to the same version |

## Authentication and publishing

| Option | Description |
| --- | --- |
| `--auth-type web\|legacy` | Login method |
| `--scope @team` | Scope to use for login |
| `--otp CODE` | One-time password |
| `--tag TAG` | Publish or tag name |
| `--access public\|restricted` | Access level |
| `--dry-run` | Do not save or send |
| `--pack-destination PATH` | Output location for `pack` |
| `--audit-level LEVEL` | Severity that makes `audit` fail |

## Supported compatibility options

`--no-audit`, `--no-fund`, `--package-lock`, `--foreground-scripts`, `--bin-links`, `--install-links`, `--provenance`, `--prefer-offline`, `--prefer-online`, `--update-notifier`, `--save`, `--yes`, and others are accepted. Some have no effect.

## Related pages

- [Commands](commands.md)
- [Output and progress](cli-output.md)
- [.npmrc](reference/npmrc.md)
