# Development and verification

Steps for contributing to tnpm development.

## Requirements

- A Rust 2024 edition toolchain
- A C compiler
- Node.js (when running benchmarks)

## Build and checks

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Tests

CLI tests live in `tests/commands/`. They do not use an external npm registry; they verify behavior against a local HTTP server.

```sh
cargo test --test commands
cargo test --test commands commands::install::
```

## Benchmarks

See [Benchmarks](benchmarks.md) for how to run the benchmarks.

## Release

Update the version in `Cargo.toml` and `Cargo.lock`, commit, and push a tag in the form `v<version>`. GitHub Actions builds executables for each platform and `SHA256SUMS`, and publishes them to GitHub Releases.

If the tag version does not match the version in `Cargo.toml`, nothing is published.

## Related pages

- [How tnpm works](architecture.md)
- [Benchmarks](benchmarks.md)
- [Guide for coding agents](https://github.com/taisan11/tnpm/blob/main/AGENTS.md)
