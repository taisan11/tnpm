# JSR and URL imports

## JSR packages

```sh
tnpm add jsr:@luca/cases
tnpm add 'jsr:@luca/cases@^1'
tnpm view jsr:@luca/cases version
```

Add JSR packages in the form `jsr:@scope/package@range`. They use the official npm-compatible distribution, so you can install, update, and remove them like regular packages.

```json
{
  "dependencies": {
    "@luca/cases": "jsr:@luca/cases@^1.0.0"
  }
}
```

JSR uses `https://npm.jsr.io/` by default. `--registry` does not change where JSR packages are fetched from. To change it, set `@jsr:registry` in `.npmrc`.

Export subpaths cannot be specified at install time. After installation, use them as usual with `import ... from '@luca/cases'` or published subpaths.

## Importing without installation

Direct execution (`tnpm run ./main.ts`) supports JSR, npm, and HTTP(S) imports directly.

```ts
import { camelCase } from 'jsr:@luca/cases@1';
import { something } from 'jsr:@scope/package@^1/feature';
import value from 'npm:some-package@1';

console.log(camelCase('hello world'));
```

```sh
tnpm run ./main.ts
tnpm run --offline ./main.ts
tnpm run --no-cache ./main.ts
```

- If a matching package is installed in the project, it is used.
- Otherwise it is fetched into an execution cache (`~/.tnpm/exec/`). The project's `package.json` and `node_modules` are not modified.
- Install scripts of automatically fetched packages are not run. If a package needs a build, `tnpm add` it before use.
- `--offline` uses only the cache. `--no-cache` fetches again.

## HTTP(S) imports

```ts
import { value } from 'https://example.com/lib/value.ts';
const { extra } = await import('https://example.com/lib/extra.js');
```

You can directly import JavaScript / TypeScript modules served over HTTP(S). Relative imports, dynamic imports, and TypeScript transformation are supported.

- Supports JavaScript / TypeScript / JSON. HTML and unsupported formats cannot be loaded.
- For JSON imports, add `with { type: 'json' }`.
- Use `npm:` or `jsr:` for package references from URL modules.
- HTTP(S) CommonJS is not supported. It is treated as ESM.
- Authentication uses URL-scoped settings in `.npmrc`. Usernames and passwords cannot be written in the URL.
- HTTPS pages cannot load HTTP resources.

URL contents are cached. Use `--no-cache` to get the latest content, or `--offline` to run without network access.

::: tip Reproducibility
URL contents are not pinned in `tnpm-lock.json`. To make builds reproducible, use versioned URLs or install packages as dependencies.
:::

## Notes

- These features are only available when executing files directly. They do not apply to `node ...` scripts in `package.json`.
- Imported code runs with normal user privileges. It is not sandboxed.
- Deno APIs, import maps, running a URL as an entry point, and type checking are not supported.
