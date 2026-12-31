# Authentication and package publishing

You can log in to npm-compatible registries, pack and publish packages, and manage tags.

## Login

```sh
tnpm login
tnpm login --registry https://registry.example.com/npm/ --scope @team
tnpm login --auth-type legacy
tnpm adduser --auth-type legacy
tnpm whoami
tnpm logout
```

- Web login is the default. Open the displayed URL in your browser to authenticate. The browser does not open automatically.
- `--auth-type legacy` prompts for a username and password.
- Credentials are saved in the user `.npmrc` (default `~/.npmrc`). The project `.npmrc` is not modified.
- `--scope @team` saves the team's registry and credentials.
- `logout` removes saved credentials and revokes the token.
- `whoami` shows the logged-in username.

Credentials are stored scoped to the registry, such as `//host/path/:_authToken`, and are not sent to unrelated sites.

## Checking before publishing

```sh
tnpm pack --dry-run
tnpm pack --dry-run --json
```

`pack` bundles a package into an npm-format tarball. `--dry-run` does not save it. `--pack-destination` sets the destination.

Included files:

- `package.json`, README, LICENSE, `main`, `bin`
- files matching paths or globs in `files`
- if `files` is not present, files selected according to `.npmignore` (or `.gitignore` if absent)

When `files` is specified, it takes precedence over root `.npmignore` / `.gitignore`.

The following files are never published:

- `node_modules`, `.git` / `.hg` / `.svn` / `.tnpm`
- `.npmrc`, ignore files, `.env` / `.env.*`
- `*.pem`, `*.key`, `id_rsa`, `id_ed25519`
- existing `*.tgz`, lockfiles, `.DS_Store`, log files
- symlinks

These are forced exclusions and are not included even if listed in `files`. Always check with `--dry-run` that no secrets are included.

## Publishing

```sh
tnpm publish --dry-run
tnpm publish --dry-run --ignore-scripts
tnpm publish
tnpm publish --access public
tnpm publish ./packages/widget --tag next --otp 123456
```

- The target is a local directory. If omitted, the current directory is used.
- `name` and a canonical `version` are required.
- `private: true` packages cannot be published (`pack` is possible).
- Rewrite dependencies containing `workspace:` before publishing.
- `--dry-run` does not upload, but pre-upload scripts still run. Add `--ignore-scripts` to avoid side effects.
- `publish` does not save the tarball locally.

### publishConfig

```json
{
  "publishConfig": {
    "registry": "https://registry.example.com/",
    "tag": "next",
    "access": "public"
  }
}
```

Only string `registry` / `tag` / `access` can be set. CLI options take precedence. `--access restricted` is only available for scoped packages.

### Build scripts

pack / publish run the following scripts:

- `pack`: `prepack` → `prepare` → create → `postpack`
- `publish`: `prepublishOnly` → `prepack` → `prepare` → create → upload → `publish` → `postpublish`

Disable them with `--ignore-scripts` or `ignore-scripts=true`.

### Two-factor authentication

When publishing requires two-factor authentication, follow the displayed instructions or specify `--otp CODE`. In interactive mode, you are prompted for a one-time password.

## dist-tag

```sh
tnpm dist-tag ls @team/widget
tnpm dist-tag ls @team/widget --json
tnpm dist-tag add @team/widget@1.2.3 next
tnpm dist-tag rm @team/widget next
```

Display, add, and remove tags for published packages. The version for `add` must be a full version number. If the tag is omitted, it uses `--tag`, then the `tag` setting, then `latest`. Changes require authentication.

## Not supported

- `unpublish` / `deprecate` / `owner` / `access` / `token` / `profile` management
- provenance / OIDC trusted publishing
- direct pack / publish from Git or URLs
- packing bundled dependencies
- publishing all workspaces at once

## Related pages

- [.npmrc](reference/npmrc.md)
- [Output and progress](cli-output.md)
