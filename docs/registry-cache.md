# Cache

tnpm caches registry information and packages in `~/.tnpm/cache`. The cache is shared across multiple projects.

## Managing the cache

```sh
tnpm cache
tnpm cache --json
tnpm cache rm
```

- `tnpm cache` shows cache usage by type.
- `tnpm cache rm` removes tnpm caches (`~/.tnpm/cache` and `~/.tnpm/exec`). It does not remove npm's cache or project `node_modules`.
- If `store-dir` is set to a location other than `~/.tnpm/cache`, that location is not targeted by `cache rm`.

Do not run other tnpm commands while the cache is being removed.

## Controlling cache use

| Option | Behavior |
| --- | --- |
| (default) | Use the cache and update it as needed |
| `--offline` | Do not connect to the network; use only the cache. Error if something is missing |
| `--no-cache` | Fetch without reading or writing the cache |
| `--prefer-offline` | Use the cache when fetching fails |

`--offline` and `--no-cache` cannot be combined.

Registry information is cached for a period; after it expires, tnpm checks for changes before reusing it. Authenticated fetch results are not stored in the cache.

## Shared store

`store-dir` (default `~/.tnpm/cache`) holds extracted packages and files shared by the isolated layout. Reusing packages from the cache makes later installs faster.

To move the cache to another location, set `store-dir` in `.npmrc`. Existing caches are not moved automatically.

```ini
store-dir=/absolute/path/to/store
```

Editing shared files directly can affect other projects. See [Installation and lockfile](install-and-lockfile.md) for details.
