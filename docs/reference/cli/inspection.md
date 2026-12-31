# Inspection and diagnostics

## `ls` {#ls}

```sh
tnpm ls
tnpm ls --all
tnpm ls --depth=1 --json
tnpm ls react
tnpm ls -g
```

Shows installed dependencies. By default only direct dependencies are shown. `--all` / `-a` includes transitive dependencies, and `--depth=N` sets the depth. Exits with code 1 if a required dependency is missing or a version does not match.

## `view` {#view}

```sh
tnpm view react
tnpm view react version
tnpm view 'react@^19' dist.tarball --json
tnpm view jsr:@luca/cases version
```

Shows registry information. Use `--json` for JSON output and `--no-cache` to fetch without the cache. You can specify a version, tag, or range, and fields can use dot notation or array indices. Omitting the package name or passing `.` uses the name from `package.json`.

## `explain` / `why` {#explain}

```sh
tnpm why react
tnpm explain 'react@^19' --json
tnpm explain node_modules/parent/node_modules/react
```

Uses `tnpm-lock.json` to show which dependencies require the package and its path from the root. It does not inspect the actual `node_modules`. Errors if nothing is found.

## `audit` {#audit}

```sh
tnpm audit
tnpm audit --omit=dev --audit-level=high
tnpm audit --json --audit-level=none
```

Queries a vulnerability database for registry dependencies in the lockfile. `node_modules` is not required. `--audit-level` sets the severity threshold for failure (`info` / `low` / `moderate` / `high` / `critical` / `none`). There is no automatic fix. Cannot be used with `--offline`.

## `verify` {#verify}

```sh
tnpm verify
tnpm verify --json
```

Checks whether installed files have changed and whether the shared cache is corrupted. Exits with code 1 if problems are found.

## `fund` {#fund}

```sh
tnpm fund
tnpm fund --json
```

Displays funding URLs from the `funding` field of installed dependencies. Does not open a browser. You cannot filter by package name.

## Related pages

- [Security and diagnostics](../../security-and-diagnostics.md)
- [Output and progress](../../cli-output.md)
