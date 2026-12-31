# Benchmarks

Measurement scripts for comparing tnpm's speed against npm and Bun. Results are stored in the GitHub repository.

## Running

```sh
cargo build --release
npm --prefix benchmarks install --ignore-scripts --no-audit --no-fund
node benchmarks/bench.mjs
```

You can pass options to control the run.

```sh
node benchmarks/bench.mjs --samples=50
node benchmarks/bench.mjs --tools=tnpm,bun
node benchmarks/bench.mjs --filter='warm cache'
node benchmarks/install.mjs --samples=20 --warmup=3
```

## What is measured

- Command startup time (`ls`, `view`, `version`, and so on)
- Installs with and without a warm cache
- Dependency resolution performance
- Registry cache performance

Local measurements use a local HTTP server and fixed fixtures. Measurements that connect to the public npm registry run only when `--live` is specified.

## Results and details

For measurement conditions, command details, and past results, see [benchmarks/README.md](https://github.com/taisan11/tnpm/blob/main/benchmarks/README.md) and the [results index](https://github.com/taisan11/tnpm/blob/main/benchmarks/results/README.md).
