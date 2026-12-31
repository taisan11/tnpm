# Authentication and publishing

Logging in to an npm-compatible registry, packing and publishing packages, and managing tags. For details, see [Authentication and publishing](../../publishing.md).

## `login` / `adduser` {#login}

```sh
tnpm login
tnpm login --registry https://registry.example.com/ --scope @team
tnpm login --auth-type=legacy
tnpm adduser --auth-type=legacy
```

By default, uses Web login in the browser. Open the displayed URL. `--auth-type=legacy` prompts for a username and password. Credentials are saved in the user's `.npmrc`.

## `logout` / `whoami` {#logout}

```sh
tnpm whoami
tnpm whoami --json
tnpm logout
```

`whoami` shows the logged-in username. `logout` removes saved credentials.

## `pack` {#pack}

```sh
tnpm pack
tnpm pack ./packages/widget --pack-destination ./artifacts
tnpm pack --dry-run --json
```

Packs a local directory into an npm-format tarball. `--dry-run` does not write the file. For included and excluded files, see [Authentication and publishing](../../publishing.md). `--dry-run` still runs preparation scripts; pass `--ignore-scripts` as well to avoid them.

## `publish` {#publish}

```sh
tnpm publish --dry-run --ignore-scripts
tnpm publish --access=public
tnpm publish ./packages/widget --tag=next --otp=123456
```

Publishes a package to the registry. Requires `name` and a canonical `version`. Packages with `private: true` cannot be published. `publishConfig` supports `registry` / `tag` / `access`; CLI values take precedence.

## `dist-tag` {#dist-tag}

```sh
tnpm dist-tag ls @team/widget
tnpm dist-tag add @team/widget@1.2.3 next
tnpm dist-tag rm @team/widget next
```

Lists, adds, or removes tags on published packages. `add` requires a full version. Changes require authentication. `--dry-run` is not available.

## Common options

| Option | Description |
| --- | --- |
| `--registry URL` | Target registry |
| `--auth-type web\|legacy` | Login method |
| `--scope @team` | Scope to use for login |
| `--otp CODE` | One-time password |
| `--tag TAG` | Publish or tag name |
| `--access public\|restricted` | Access level |
| `--dry-run` | Do not save or send with `pack` / `publish` |
| `--pack-destination PATH` | Output location for `pack` |
