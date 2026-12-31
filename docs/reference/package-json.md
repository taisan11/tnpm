# package.json

Main fields used by tnpm. Fields not listed here are preserved, but not all npm features are available.

## Basics

| Field | Description |
| --- | --- |
| `name` | Package name. Required for publishing |
| `version` | Version. Used for publishing, the `version` command, and workspaces |
| `private` | If `true`, the package cannot be published |
| `description` / `license` | Defaults created by `init`; also used in publish metadata |
| `main` | Default created by `init`; included when packing |
| `bin` | Executable commands. Linked into `node_modules/.bin` |
| `funding` | Funding URLs shown by `tnpm fund` |
| `scripts` | Scripts. Used by `tnpm run` and lifecycle hooks |
| `files` | Files included by `pack` / `publish` |

## Dependencies

```json
{
  "name": "example",
  "version": "1.0.0",
  "dependencies": {
    "react": "^19.0.0",
    "util-alias": "npm:real-util@^2",
    "@luca/cases": "jsr:@luca/cases@^1"
  },
  "devDependencies": {
    "typescript": "^5.0.0"
  },
  "optionalDependencies": {},
  "peerDependencies": {
    "react-dom": "^19.0.0"
  },
  "peerDependenciesMeta": {
    "react-dom": { "optional": true }
  }
}
```

- `dependencies`: Regular dependencies
- `devDependencies`: Development dependencies. Can be skipped with `--omit=dev` or `--production`
- `optionalDependencies`: Dependencies that may be skipped if incompatible with the environment
- `peerDependencies`: Dependencies required alongside the package. Resolved automatically by default
- `peerDependenciesMeta`: Set `"optional": true` to make a peer optional

Versions can be written as `^1.2.3`, `~1.2.3`, `1.2.3`, `>=1`, `*`, `latest`, and so on. `npm:` aliases, `jsr:`, `file:`, Git, HTTP(S) tarballs, and `workspace:` are also supported. See [Workspaces and dependency sources](../dependency-sources.md) for details.

## workspaces and overrides

```json
{
  "private": true,
  "workspaces": ["packages/*"],
  "overrides": {
    "some-dependency": "^2.0.0",
    "parent@^1": { "child": "^3.0.0" }
  },
  "trustedDependencies": ["my-native-addon"]
}
```

- `workspaces`: Workspace directories. Can also be specified in `pnpm-workspace.yaml` / `tnpm-workspace.yaml`
- `overrides`: Force versions of transitive dependencies. Root `package.json` only
- `trustedDependencies`: Dependency names allowed to run install scripts. Root only

After changing `workspaces` or `overrides`, update the lockfile with `tnpm install`.

## engines and platform

| Field | Description |
| --- | --- |
| `engines.node` / `engines.bun` / `engines.tnpm` | Required versions. Warn on mismatch (error with `--engine-strict`) |
| `engines.bun` only | Uses Bun as the execution engine |
| `os` / `cpu` / `libc` | Supported OS / CPU / libc |
| `binding.gyp` | Runs `node-gyp rebuild` if `install` / `preinstall` is absent |

`engines.npm` is not used. Native builds require Node.js, Python, and a C/C++ compiler.

## Publishing

```json
{
  "name": "@team/widget",
  "version": "1.2.3",
  "files": ["dist/**", "README.md"],
  "publishConfig": {
    "registry": "https://registry.example.com/",
    "tag": "next",
    "access": "public"
  }
}
```

Only `registry` / `tag` / `access` are supported in `publishConfig`. See [Authentication and publishing](../publishing.md) for details.

## Scripts

```json
{
  "scripts": {
    "dev": "vite --host",
    "build": "tsc && vite build",
    "prebuild": "echo preparing",
    "postbuild": "echo completed"
  }
}
```

`tnpm run build` runs `prebuild` → `build` → `postbuild` in order. Dependency install scripts are allowlisted by default. See [Scripts and execution](cli/execution.md) and [Security and diagnostics](../security-and-diagnostics.md) for details.
