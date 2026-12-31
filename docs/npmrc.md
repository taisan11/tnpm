# .npmrc configuration

tnpm reads `.npmrc` files in the same format as npm. Project settings go in `.npmrc` at the project root, and user-wide settings go in `~/.npmrc`.

## Precedence

Settings later in the list take precedence.

1. tnpm defaults
2. global npmrc (usually `<prefix>/etc/npmrc`)
3. user npmrc (usually `~/.npmrc`)
4. project root `.npmrc`
5. `npm_config_*` environment variables
6. command-line options

Change config file locations with `--userconfig` / `--globalconfig`.

## Syntax

```ini
# Comment
registry=https://registry.npmjs.org/
node-linker=isolated
minimum-release-age=720
omit[]=dev
omit[]=optional
store-dir="~/tnpm-store"
```

- Write `key=value`. Keys without a value become `true`.
- `#` and `;` are comments.
- Repeating `key[]=value` creates an array.
- `${NAME}` expands environment variables. Undefined variables do not error and are left as-is. `${NAME?}` becomes empty if undefined.
- For path settings, `~/` expands to the home directory.
- Environment variables can be written like `npm_config_node_linker` (underscores are treated as hyphens).

## Common settings

| Setting | Default | Description |
| --- | --- | --- |
| `registry` | `https://registry.npmjs.org/` | Package fetch source |
| `@scope:registry` | none | Per-scope fetch source |
| `@jsr:registry` | `https://npm.jsr.io/` | JSR package fetch source |
| `node-linker` | `isolated` | `isolated` or `hoisted` |
| `store-dir` | `~/.tnpm/cache` | Shared store and cache location (absolute path) |
| `minimum-release-age` | `720` | Minutes before a new version can be used (0 disables) |
| `ignore-scripts` | `false` | Do not run scripts |
| `omit` | none | Do not place `dev` / `optional` / `peer` |
| `audit-level` | `info` | Severity at which `audit` fails |
| `toolchain-tsrs` | `auto` | Condition for replacing `tsc` with tsrs |

For other settings, see the [.npmrc reference](reference/npmrc.md).

## Authentication

Configure credentials to match the fetch URL.

```ini
@team:registry=https://registry.example.com/npm/
//registry.example.com/npm/:_authToken=${NPM_TOKEN}
```

Do not write tokens in the repository. Using environment variables is recommended.

The following formats are available for authentication:

- `//host/path/:_authToken`: Bearer token
- `//host/path/:_auth`: base64 Basic authentication
- `//host/path/:username` and `:_password`: username and base64 password
- `//host/path/:certfile` and `:keyfile`: client certificate
- `cafile`: CA certificate

Unscoped `_authToken` etc. are an error. `tnpm get` does not display credentials.

## Checking settings

```sh
tnpm get registry
tnpm get node-linker store-dir
tnpm get --json
```

`tnpm get` displays active npm settings, not `package.json`.

`npm config set` / `npm config edit` do not exist. Edit `.npmrc` directly.
