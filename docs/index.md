---
layout: home

hero:
  name: tnpm
  text: Fast and simple package management
  tagline: Guide and reference for the Rust-based npm-compatible package manager

features:
  - title: npm-compatible basics
    details: Install, ci, run, exec, and publishing commands with their supported options.
  - title: Configuration reference
    details: Fields, precedence, and examples for package.json and .npmrc are documented.
  - title: Isolated layout and shared store
    details: How hoisted and isolated layouts work, including file hard links and Windows junctions.
  - title: Implementation documentation
    details: Separate chapters for the CLI, resolution, registry, lockfile, and runner responsibilities.
---

## Quick start

```sh
tnpm init -y
tnpm add react
tnpm add typescript -D
tnpm run build
```
