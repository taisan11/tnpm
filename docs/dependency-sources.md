# Workspaces and dependency sources

## Workspaces

Declare `workspaces` in the root `package.json`, or `packages` in `pnpm-workspace.yaml` / `tnpm-workspace.yaml`, to manage multiple packages as one project.

```json
{
  "private": true,
  "workspaces": ["packages/*"]
}
```

```yaml
# pnpm-workspace.yaml
packages:
  - "packages/*"
```

```sh
tnpm install
tnpm add typescript -D -w my-package
tnpm uninstall typescript -w my-package
tnpm run -w my-package build
tnpm run --workspaces --if-present test
tnpm run --workspaces --parallel build
tnpm run --workspaces --topological --concurrency 4 build
tnpm run -r --filter "...my-package" build
tnpm run -r --filter "my-package..." --filter "!docs" build
```

- `-w NAME` / `--workspace NAME`: select a workspace. Can be given by name, relative directory, or parent directory.
- `--workspaces` / `-r`: select all workspaces.
- `--filter` / `-F`: filter by name, glob, or path. `pkg...` is that package and its dependencies, `...pkg` is its dependents, and `!` excludes.
- `--parallel` / `--concurrency N`: run selected workspaces in parallel.
- `--topological`: run workspaces in dependency order, dependencies first.

All workspaces share one `tnpm-lock.json`. Dependencies between workspaces can use normal version ranges or `workspace:*` / `workspace:^` / `workspace:~`. Manifests containing `workspace:` cannot be published as-is, so rewrite them before publishing.

## Local dependencies

```sh
tnpm add ./packages/helper
tnpm add ./helper.tgz
tnpm add 'helper@file:../helper'
```

A directory specified with `file:` is copied and installed. `.git` and `node_modules` are excluded. Reinstalling updates it to the latest contents. Directories containing symlinks cannot be installed.

Local tarballs can also be specified with `file:`.

## Tarball URLs

```sh
tnpm add https://example.com/helper-1.0.0.tgz
tnpm add 'helper@https://example.com/helper.tgz'
```

HTTP(S) tarballs can be added as direct dependencies. If authentication is required, configure URL-scoped authentication in `.npmrc`. Usernames or passwords cannot be included in the URL.

## Git dependencies

```json
{
  "dependencies": {
    "helper": "git+https://example.com/team/helper.git#v1.0.0",
    "another": "github:team/another#semver:^2.0.0"
  }
}
```

Supports Git URLs, `github:` / `gitlab:` / `bitbucket:`, and GitHub's `owner/repo` form. After `#`, specify a commit, tag, branch, or `semver:` range.

The Git command must be on `PATH`. Submodules and `file:` dependencies inside repositories are not supported. Use SSH or Git credential helpers for authentication. URLs containing passwords cannot be used.

## overrides

Use `overrides` in the root `package.json` to force versions of transitive dependencies.

```json
{
  "dependencies": { "shared": "^2.0.0", "parent": "^1.0.0" },
  "overrides": {
    "shared": "$shared",
    "parent@^1": {
      ".": "^1.0.0",
      "child": "^3.0.0"
    }
  }
}
```

- Simple: `"package": "^2.0.0"`
- Version-conditioned: `"parent@^1": { "child": "^3.0.0" }`
- Replace the package itself: `"."`
- Reference a direct dependency spec: `"$name"`

`overrides` can only be written in the root `package.json`. After changing them, run `tnpm install` to update the lockfile.

## npm: aliases

```json
{
  "dependencies": {
    "my-util": "npm:real-util@^2"
  }
}
```

The form `alias@npm:real-package@range` installs a package under another name. You can also add one with `tnpm add 'my-util@npm:real-util@^2'`. Nested `npm:` is not supported.

## engines and native builds

- Mismatched `engines.node` / `engines.bun` / `engines.tnpm` produce warnings. `--engine-strict` turns them into errors.
- Dependencies with mismatched `os` / `cpu` / `libc` cannot be installed. Those in `optionalDependencies` are skipped.
- Packages with `binding.gyp` and no `install` / `preinstall` script run `node-gyp rebuild`. Node.js, Python, and a C/C++ compiler must be provided separately.

To allow dependency package build scripts such as native builds, add the package to `trustedDependencies`. See [Security and diagnostics](security-and-diagnostics.md).
