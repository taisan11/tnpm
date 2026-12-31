# Runner

`tnpm run` can run scripts in `package.json` and JavaScript / TypeScript files directly. If a script and a file have the same name, the script takes precedence.

```sh
tnpm run build -- --watch
tnpm run ./src/main.ts -- --port 3000
tnpm run ./src/main.js
tnpm run --engine=bun ./src/main.ts
```

## Engine selection

By default, Node.js is used. The engine is chosen in the following priority order:

1. `--engine=node` or `--engine=bun`
2. `engine=node` / `engine=bun` in `.npmrc`
3. `engines` in `package.json` (Bun when only `bun` is specified)

Pass engine options before the script or file name, as in `tnpm run --engine=bun ./main.ts`.

- Using Bun requires `bun` on `PATH`.
- When running a file with Bun, Bun's own transformation and module resolution are used. Automatic dependency installation is not performed.
- In scripts and lifecycle hooks, `node` on `PATH` is replaced with Bun. Executables specified by absolute path or commands run outside tnpm are not changed.

## Direct file execution

- Can run `.js` / `.jsx` / `.mjs` / `.cjs` / `.ts` / `.tsx` / `.mts` / `.cts`.
- With Node.js, Node 22.15 or newer is required (23.5 or newer for the Node 23 line).
- TypeScript is transformed and run. Type checking is not performed, so run `tsc --noEmit` etc. separately if needed.
- Some settings such as `paths` in `tsconfig.json` are used, but not all compiler options and source maps are supported.
- Arguments for the file are passed through directly without a shell.
- When running a file directly, `pre` / `post` scripts are not run.
- Specify the file path or file name, as in `tnpm run ./main.ts`.

## Import resolution

Direct execution supports the following imports:

- `jsr:@scope/package@range` / `jsr:@scope/package@range/subpath`
- `npm:package@range` / `npm:package@range/subpath`
- `https://example.com/module.ts`
- Packages in the project's `node_modules`

See [JSR and URL imports](jsr-and-url-imports.md) for details.

Use `--offline` to use only the cache, or `--no-cache` to fetch again.

::: warning
Remote code runs with normal user privileges. It is not sandboxed.
:::

## Package scripts

```json
{
  "scripts": {
    "build": "vite build",
    "prebuild": "echo preparing",
    "postbuild": "echo done"
  }
}
```

`tnpm run build` runs `prebuild` → `build` → `postbuild` in that order. `--ignore-scripts` stops only the pre/post hooks and still runs the specified script.

- Arguments are passed to the main script, not to hooks.
- `--if-present` does not error when the script does not exist (or when local bins or files are not found).
- `node_modules/.bin` is added to `PATH`.
- Environment variables such as `npm_package_name` / `npm_package_version` / `npm_lifecycle_event` are available in scripts.
- Scripts are run directly in the shell. The tnpm runner does not apply to scripts that run `node ...`.
