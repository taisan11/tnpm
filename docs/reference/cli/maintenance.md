# Management and maintenance

## `get` {#get}

```sh
tnpm get registry
tnpm get node-linker store-dir
tnpm get --json
```

Shows effective npm configuration. It does not retrieve `package.json`. Authentication tokens and passwords are not shown. See [.npmrc](../npmrc.md) for details.

## `cache` {#cache}

```sh
tnpm cache
tnpm cache --json
tnpm cache rm
```

Shows cache usage. `cache rm` deletes tnpm's cache. It does not delete the npm cache, the project's `node_modules`, or `tnpm-lock.json`.

::: warning
If you have changed `store-dir`, that directory is not affected by `cache rm`. Also, do not run other tnpm commands while the cache is being deleted.
:::

## `upgrade` {#upgrade}

```sh
tnpm upgrade
tnpm upgrade --json
```

Updates tnpm itself to the latest stable release. Requires write permission to the install location. Takes no arguments.

## `alias` {#alias}

```sh
tnpm alias create
tnpm alias delete
```

Makes `npm` commands available through tnpm. On Unix, adds an alias to bash / zsh / fish configuration files. On Windows, creates `npm.cmd` / `npm.ps1`. Does not modify the original npm. Open a new terminal after making changes.

## `version` {#version}

```sh
tnpm version
tnpm version patch
tnpm version prerelease --preid=beta
tnpm version minor --no-git-tag-version
```

Shows version information, or updates the version in `package.json` and `tnpm-lock.json`. Accepts `major` / `minor` / `patch` / `premajor` / `preminor` / `prepatch` / `prerelease` / `from-git` or an explicit version. In a Git repository, creates a commit and tag when the working tree is clean. Disable with `--no-git-tag-version`.

## `rebuild` {#rebuild}

```sh
tnpm rebuild
tnpm rebuild esbuild
tnpm rebuild my-native --trust my-native
```

Re-runs build scripts and command links for installed dependencies. Does not modify `package.json` or the lockfile, and does not access the network. With `--ignore-scripts`, only command links are recreated.

## `maintenance` {#maintenance}

The commands on this page can be used while checking current settings with `tnpm get`. For all options of each command, see the [CLI reference](../../cli.md).
