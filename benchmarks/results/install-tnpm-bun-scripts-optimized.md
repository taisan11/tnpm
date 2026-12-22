# Cloudflare Workers template — warm-cache install benchmark

Measured: 2026-12-22T11:28:25.408Z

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
| clean install / warm cache | tnpm | 1292.091 | 1270.797 | 1462.529 | 1250.265 | 1462.529 |
| clean install / warm cache | bun | 1255.454 | 1230.535 | 1438.055 | 1225.921 | 1438.055 |
| clean install / cold Bun + tnpm caches | tnpm | 3718.370 | 3448.717 | 5151.694 | 3076.702 | 5151.694 |
| clean install / cold Bun + tnpm caches | bun | 4625.468 | 4480.631 | 5128.258 | 4410.575 | 5128.258 |
| no-op install / warm cache | tnpm | 7.807 | 7.801 | 7.996 | 7.652 | 7.996 |
| no-op install / warm cache | bun | 6.155 | 6.136 | 6.316 | 6.067 | 6.316 |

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
