# TypeScript toolchain

tnpm automatically replaces `tsc` run from `tnpm run` with tsrs in TypeScript 7.1 projects. No need to rewrite `package.json` scripts.

```json
{
  "scripts": {
    "check": "tsc --noEmit",
    "build": "tsc -p tsconfig.build.json"
  }
}
```

## Configuration

Change the behavior in `.npmrc`.

```ini
toolchain-tsrs=auto
```

| Value | Behavior |
| --- | --- |
| `auto` (default) | Replace only when the project's `typescript` is 7.1.x |
| `on` | Replace regardless of the TypeScript version |
| `off` | Do not replace |

You can also set it with the environment variable `npm_config_toolchain_tsrs`. Settings are overridden in the order `.npmrc`, environment variable, CLI.

## Notes

- The `tsc` command itself is replaced with tsrs, not just type checking vs. execution. `--noEmit`, normal builds, and watch mode work.
- `--init` and `--showConfig` are not supported; if the original `tsc` exists, it is used.
- Specifying a path directly, such as `node node_modules/typescript/bin/tsc`, is not replaced.
- Applies to scripts run by `tnpm run` and their pre/post hooks. `tnpm exec tsc`, scripts during dependency installation, and `import "typescript"` are not covered.
- TypeScript versions and the tsrs compatible version do not match completely. Check that type errors and output do not differ before using it. If there are problems, set `toolchain-tsrs=off`.
- Works offline. On first run, it prepares extraction.
