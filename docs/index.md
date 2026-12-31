---
layout: home

hero:
  name: tnpm
  text: Fast and simple package management
  tagline: An npm-compatible package manager written in Rust
  actions:
    - theme: brand
      text: Get started
      link: /getting-started
    - theme: alt
      text: Explore commands
      link: /reference/cli/
    - theme: alt
      text: GitHub
      link: https://github.com/taisan11/tnpm

features:
  - title: Familiar npm commands
    details: Supports everyday operations such as install, ci, add, run, exec, outdated, update, and publish.
    link: /reference/cli/
    linkText: Command reference
  - title: Fast installs
    details: Parallel fetching and a shared cache keep repeated installs quick.
    link: /installation
    linkText: Installation
  - title: Workspaces and dependency sources
    details: "Supports workspaces, local dependencies, Git dependencies, JSR, npm: aliases, and overrides."
    link: /dependency-sources
    linkText: Learn more
  - title: Safe defaults
    details: Only trusted dependency scripts run, and new releases wait 12 hours by default.
    link: /security-and-diagnostics
    linkText: Security settings
  - title: Run JS / TS directly
    details: Run files directly with Node.js or Bun, including JSR, npm, and URL imports.
    link: /runner
    linkText: Runner
  - title: Publishing and versioning
    details: Includes login, pack, publish, and dist-tag, along with version bumps and cache management.
    link: /publishing
    linkText: Auth and publishing
---

## Quick start

```sh
tnpm init -y
tnpm add react
tnpm add typescript -D
tnpm run build
```

tnpm uses its own `tnpm-lock.json` and does not read or write npm's `package-lock.json`. By default, dependencies are installed in an isolated layout so that unintended dependencies are not visible. Before adopting tnpm, check [Compatibility and limitations](/compatibility).

## Find by topic

- **Getting started** → [Getting started](/getting-started), [Installation](/installation)
- **Commands** → [Commands](/reference/cli/), [CLI reference](/cli)
- **Configuration** → [package.json](/reference/package-json), [.npmrc](/reference/npmrc)
- **Team development** → [Workspaces and dependency sources](/dependency-sources), [Auth and publishing](/publishing)
- **Safety** → [Security and diagnostics](/security-and-diagnostics)
- **Differences from npm** → [Compatibility and limitations](/compatibility)
- **All pages** → [Documentation index](/README)
