# .npmrc reference

Main settings read by tnpm. For syntax, see [.npmrc](../npmrc.md).

## Precedence

Defaults → global npmrc → user npmrc → project `.npmrc` → `npm_config_*` environment variables → command-line options, with later entries taking precedence.

## Main settings

| Setting | Default | Description |
| --- | --- | --- |
| `registry` | `https://registry.npmjs.org/` | Package download source |
| `@scope:registry` | none | Download source per scope |
| `@jsr:registry` | `https://npm.jsr.io/` | JSR source (not changed by `--registry`) |
| `node-linker` | `isolated` | `isolated` or `hoisted` |
| `package-import-method` | `auto` | Import method for hoisted layouts: `auto` / `hardlink` / `copy` / `clone-or-copy` |
| `store-dir` | `~/.tnpm/cache` | Shared store and cache location (absolute path) |
| `minimum-release-age` | `720` | Minutes before new versions can be used; `0` disables |
| `advisory-check` | `on` | Known malware check: `on` / `off` / `required` |
| `advisory-url` | OSV URL | Source for malware information |
| `security-scanner` | none | Security scanner to use |
| `build-sandbox` | `false` | Run dependency builds in a sandbox |
| `ignore-scripts` | `false` | Do not run scripts |
| `engine` | none | Execution engine: `node` or `bun` |
| `engine-strict` | `false` | Treat `engines` mismatches as errors |
| `legacy-peer-deps` | `false` | Do not resolve peers automatically |
| `strict-peer-deps` | `false` | Treat peer version mismatches as errors |
| `omit` / `omit[]` | none | Omit `dev` / `optional` / `peer` |
| `production` | `false` | Do not install dev dependencies |
| `audit-level` | `info` | Severity that makes `audit` fail |
| `tag` | `latest` | Default dist-tag |
| `auth-type` | `web` | `login` method: `web` or `legacy` |
| `otp` | none | One-time password for publishing |
| `git-tag-version` | `true` | Create Git commits and tags in `version` |
| `tag-version-prefix` | `v` | Tag prefix for `version` |
| `allow-same-version` | `false` | Allow updating to the same version |
| `preid` | empty | Prerelease identifier |
| `toolchain-tsrs` | `auto` | When to replace `tsc` with tsrs: `auto` / `on` / `off` |
| `prefix` | `/usr/local` (`~/.local` etc. for `-g`) | Global install location |
| `cache` | `~/.npm` | npm-compatible setting; tnpm's cache location is `store-dir` |

## Authentication

Configure authentication to match the download URL.

```ini
@team:registry=https://registry.example.com/npm/
//registry.example.com/npm/:_authToken=${NPM_TOKEN}
```

| Setting | Description |
| --- | --- |
| `//host/path/:_authToken` | Bearer token |
| `//host/path/:_auth` | base64 Basic authentication |
| `//host/path/:username` and `:_password` | Username and base64 password |
| `//host/path/:certfile` / `:keyfile` | Client certificate |
| `cafile` | CA certificate |

For where credentials are stored, see [Authentication and publishing](../publishing.md).

## Other

- Path settings expand `~/`.
- `${ENV}` expands environment variables. If undefined, it is left as is; `${ENV?}` becomes empty.
- Repeated `key[]=value` entries become an array.
- Authentication keys are not shown by `tnpm get`.
- Settings not listed here can still be shown with `tnpm get`, though some have no effect.
