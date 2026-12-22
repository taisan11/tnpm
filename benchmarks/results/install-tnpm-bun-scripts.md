# Cloudflare Workers template — warm-cache install benchmark

Measured: 2026-12-22T11:15:08.854Z

- Template: https://github.com/honojs/starter/tree/main/templates/cloudflare-workers
- Commit: `7e2c3ed0a71a5ba47c9914288f1238d14d46570f`
- Apple M4; darwin/arm64; Node v26.13.1
- tnpm 0.4.10 (release); bun 1.4.5
- 10 samples and 2 warmups per CLI/case; concurrency 1; order rotated each round; no outlier removal.
- Identical installed package/version multisets validated: 74 packages. Native layouts may differ.
- Each CLI has an isolated cache. The warm case uses --offline for measured installs; the paired cold Bun/tnpm case clears each install cache before invocation and allows registry access. Script network access is not restricted; HTTP is not externally counted.
- A single npm v3 dependency graph is shared. Bun and tnpm import it into their native locks during untimed warmup. Locks and caches remain in place.
- Clean install: remove only node_modules before every invocation, outside timing. No-op: retain node_modules.
- The paired cold Bun/tnpm case clears both install caches; network transfer is included for both.
- Setup, template fetching, cache warming, cleanup, package validation and Hono import checks are outside timing.
- End-to-end subprocess time includes startup and stdout/stderr draining. OS file caches are warm.

| Case | Tool | Mean (ms) | p50 (ms) | p99 (ms) | Min (ms) | Max (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| clean install / warm cache | tnpm | 1416.317 | 1404.437 | 1455.959 | 1386.572 | 1455.959 |
| clean install / warm cache | bun | 1233.458 | 1228.048 | 1253.675 | 1225.637 | 1253.675 |
| clean install / cold Bun + tnpm caches | tnpm | 3990.115 | 3776.063 | 5277.646 | 3397.434 | 5277.646 |
| clean install / cold Bun + tnpm caches | bun | 4585.547 | 4427.710 | 4969.184 | 4339.074 | 4969.184 |
| no-op install / warm cache | tnpm | 20.968 | 20.992 | 21.310 | 20.594 | 21.310 |
| no-op install / warm cache | bun | 6.181 | 6.177 | 6.263 | 6.051 | 6.263 |

## Commands

- clean install / warm cache: `tnpm install --offline`
- clean install / warm cache: `bun install --offline`
- clean install / cold Bun + tnpm caches: `tnpm install`
- clean install / cold Bun + tnpm caches: `bun install --prefer-offline`
- no-op install / warm cache: `tnpm install --offline`
- no-op install / warm cache: `bun install --offline`

## Caveats

- Bun and tnpm both reuse extracted package caches, but cache formats, validation, and clone/link implementations differ; these are real implementation differences, not identical I/O strategies.
- Lifecycle scripts follow each tool’s default policy. Bun runs dependency scripts only for trusted packages, so the work performed is not guaranteed to be identical.
- The source manifest is unchanged. The resolved graph, source commit, raw samples and binary checksum are saved in the JSON report.
- This is one machine/run, not a claim of complete npm compatibility or cold-cache/network performance.
