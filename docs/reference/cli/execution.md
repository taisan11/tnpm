# Scripts and execution

## `run` {#run}

```sh
tnpm run
tnpm run build
tnpm run build -- --watch
tnpm run --if-present test
tnpm run ./src/main.ts -- --port 3000
tnpm build
```

- With no arguments, lists scripts (`--json` is also supported).
- Also runs `pre<SCRIPT>` and `post<SCRIPT>`. `--ignore-scripts` disables only these surrounding hooks.
- If the named script does not exist, runs a command of the same name from `node_modules/.bin`.
- Otherwise, executes a matching `.js` / `.jsx` / `.mjs` / `.cjs` / `.ts` / `.tsx` / `.mts` / `.cts` file directly.
- `--if-present` succeeds even if nothing matches.
- Arguments after the script name are passed to the script, not interpreted as tnpm options.

## `run` in workspaces

```sh
tnpm run -w app build
tnpm run --workspaces --if-present test
tnpm run --workspaces --parallel build
tnpm run --workspaces --topological --concurrency 4 build
```

| Option | Description |
| --- | --- |
| `-w NAME` / `--workspace NAME` | Select a workspace |
| `--workspaces` | Select all workspaces |
| `--filter` / `-F SELECTOR` | Filter by name, glob, or dependency relationship |
| `--parallel` | Run in parallel |
| `--concurrency N` | Run in parallel with a concurrency limit |
| `--topological` | Run starting from dependency workspaces |

## `exec` / `x` {#exec}

```sh
tnpm x tsc --version
tnpm exec --package=typescript -- tsc --version
tnpm exec --package=eslint --package=prettier --call "eslint ."
```

First runs a command from the project's `node_modules/.bin`. If not found, fetches and runs the package in `~/.tnpm/exec/`. Specify packages with `--package` / `-p` and the command with `--call` / `-c`. `--no-cache` fetches again.

## `create`

```sh
tnpm create vite my-app --template react
tnpm create vite@latest my-app
```

`create NAME` fetches and runs the `create-NAME` package. `NAME` is required. Arguments after `NAME` are passed to the package unchanged.

## `init`

```sh
tnpm init -y
tnpm init my-app
tnpm init examples/my-app
```

Creates `package.json` in the specified directory. If the file already exists, only missing fields are added. No network access is used.

## Related pages

- [Runner](../../runner.md)
- [Output and progress](../../cli-output.md)
