# Security and diagnostics

## Allowing dependency scripts

Dependency package install scripts (`preinstall` / `install` / `postinstall`, source dependency `prepare`, implicit `node-gyp` build) run only for trusted packages by default.

To allow them, use either of the following:

- Add `trustedDependencies` to the root `package.json`
- Add `--trust NAME` to the command

```json
{
  "dependencies": { "my-native": "^1.0.0" },
  "trustedDependencies": ["my-native"]
}
```

```sh
tnpm install --trust my-native
tnpm rebuild my-native --trust my-native
```

Some commonly used packages such as esbuild and sharp are allowed by default. `--trust` is valid only for that run and does not modify `package.json`. To stop all dependency scripts, specify `--ignore-scripts`.

Permission is by name and does not guarantee package safety. Add only trusted packages.

## Build sandbox

Allowed dependency scripts can be run in a sandbox.

```sh
tnpm install --build-sandbox
```

Setting `build-sandbox=true` in `.npmrc` enables it always.

- On macOS / Linux, writes are restricted to the package and a temporary directory, and network connections are also restricted.
- On Windows, only some environment variables are hidden; files and network are not restricted.
- Root and workspace's own scripts are not covered.

Not all builds run in the sandbox, so the basic rule is not to install untrusted packages.

## Waiting for new releases

To prevent accidentally installing a version right after publication, by default versions less than 12 hours (720 minutes) old are not used.

```ini
# .npmrc
minimum-release-age=720
```

Setting `0` disables it. On the command line, specify `--minimum-release-age=0`. If no version satisfies the condition, installation fails.

## Malware checking

During installation, registry packages are checked against known malware information (OSV). If a problem is found, installation aborts with `ERR_MALICIOUS_PACKAGE`.

```ini
# .npmrc
advisory-check=on
```

- `on` (default): warn and continue if the check cannot be performed
- `required`: error even if the check cannot be performed
- `off`: disabled

Bun-compatible security scanners can also be used.

```ini
security-scanner=my-scanner
```

Install the security scanner in the project beforehand.

## Checking after installation

```sh
tnpm verify
tnpm verify --json
```

`tnpm verify` checks whether package files changed after installation and whether the shared cache is corrupted. If there is a problem, it exits with code 1.

## Inspecting dependencies

```sh
tnpm why react
tnpm why 'react@^19' --json
tnpm why node_modules/parent/node_modules/react
```

`tnpm why` shows, from `tnpm-lock.json`, why a package is installed and which dependencies require it. It is not a command that inspects installed files.

## Vulnerability audit

```sh
tnpm audit
tnpm audit --audit-level=high
tnpm audit --omit=dev
tnpm audit --json
```

Queries registry packages in the lockfile against a vulnerability database. `node_modules` is not required. `--audit-level` makes the command exit with code 1 if there are issues at or above the specified severity (`info` / `low` / `moderate` / `high` / `critical` / `none`). It does not fix anything automatically.

Local, Git, URL tarballs, and workspaces themselves are excluded from the query.

## rebuild

```sh
tnpm rebuild
tnpm rebuild esbuild
tnpm rebuild 'my-native@^1' --trust my-native
```

Re-runs build scripts of installed dependencies. It does not change `package.json` or the lockfile and does not fetch packages. With `--ignore-scripts`, it only recreates command links.

## Related pages

- [Installation and lockfile](install-and-lockfile.md)
- [package.json](reference/package-json.md)
- [.npmrc](reference/npmrc.md)
