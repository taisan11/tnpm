# Command list

`tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]`

The first name that does not match a built-in command is run as a `package.json` script. For a script with the same name as a built-in command, use `tnpm run install`.

## Commands

| Command | Aliases | Description |
| --- | --- | --- |
| [`install`](dependencies.md#install) | `i`, `add` | Install or add dependencies |
| [`ci`](dependencies.md#ci) | `ic`, `clean-install` | Clean install from the lockfile |
| [`uninstall`](dependencies.md#uninstall) | `remove`, `rm` | Remove dependencies |
| [`update`](dependencies.md#update) | `u`, `up` | Update dependencies |
| [`outdated`](dependencies.md#outdated) | — | Show dependencies with available updates |
| [`prune`](dependencies.md#prune) | — | Remove unnecessary dependencies |
| [`run`](execution.md#run) | script name | Run a script or file |
| [`exec`](execution.md#exec) | `x` | Execute a command or package |
| [`create`](execution.md#create) | — | Run `create-NAME` |
| [`init`](execution.md#init) | — | Create `package.json` |
| [`ls`](inspection.md#ls) | `list` | Show installed dependencies |
| [`view`](inspection.md#view) | `info`, `show`, `v` | Show registry information |
| [`explain`](inspection.md#explain) | `why` | Show dependency paths and reasons |
| [`audit`](inspection.md#audit) | — | Check for vulnerabilities |
| [`verify`](inspection.md#verify) | — | Check files for tampering |
| [`fund`](inspection.md#fund) | — | Show funding URLs |
| [`login` / `adduser`](publishing.md#login) | — | Log in or register |
| [`logout` / `whoami`](publishing.md#logout) | — | Log out or check the current user |
| [`pack`](publishing.md#pack) | — | Create a tarball |
| [`publish`](publishing.md#publish) | — | Publish a package |
| [`dist-tag`](publishing.md#dist-tag) | `dist-tags` | Show or change tags |
| [`get`](maintenance.md#get) | — | Show configuration |
| [`cache`](maintenance.md#cache) | — | Show or delete the cache |
| [`version`](maintenance.md#version) | — | Show or update the version |
| [`rebuild`](maintenance.md#rebuild) | `rb` | Re-run build scripts |
| [`upgrade`](maintenance.md#upgrade) | — | Update tnpm |
| [`alias`](maintenance.md#alias) | — | Configure an `npm` alias |

## Notes

- For `run` / `exec` / `create`, arguments after the target name are passed to the executed command. Place tnpm options before the target.
- `--json`, `--registry`, `--userconfig`, `--globalconfig`, `--color`, and others are common to all commands.
- See the [CLI reference](../../cli.md) for the full option list.
- Exit codes are `0` on success and `1` on failure. `outdated` returns `1` when updates are available.
