# Output and progress

## Results

`install`, `add`, `update`, and `uninstall` show the packages that were added, updated, or removed.

```text
+ foo@1.2.0
~ bar 1.0.0 -> 1.1.0
- baz@2.0.0

installed 1 package, updated 1 package, removed 1 package
```

When nothing changes, tnpm prints `No package changes.` (`No packages were updated.` for `update`).

`update --json` returns JSON like this:

```json
{
  "updated": 1,
  "mode": "installed",
  "changes": [
    { "name": "app", "kind": "updated", "from": "1.0.0", "to": "1.1.0", "location": "node_modules/app" }
  ]
}
```

`mode` is one of `installed` / `lockfile` / `planned`, and `kind` is one of `added` / `updated` / `removed`.

## Progress and warnings

Results go to standard output; progress, warnings, and errors go to standard error. Progress updates the same line in a terminal and appends new lines when output is piped or written to a file. Use `--no-progress` to hide it.

JSON output does not mix with errors or progress, so you can save it with `tnpm update --json > result.json`.

## Colors

Colors are enabled automatically based on the terminal. Disable them with `--no-color` or the `NO_COLOR=1` environment variable.

## Exit codes

`0` on success and `1` on error. `outdated` returns `1` when updates are available and `0` otherwise. Commands run via `run`, `exec`, and similar propagate their exit code on failure.
