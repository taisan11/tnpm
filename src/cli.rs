use std::path::PathBuf;

static COMMAND_ALIASES: phf::Map<&'static str, &'static str> = phf::phf_map! {
    "i" => "install",
    "add" => "install",
    "remove" => "uninstall",
    "rm" => "uninstall",
    "x" => "exec",
    "why" => "explain",
};

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub command: String,
    pub arguments: Vec<String>,
    pub json: bool,
    pub no_cache: bool,
    pub all: bool,
    pub depth: Option<usize>,
    pub prefix: Option<PathBuf>,
    pub registry: Option<String>,
    pub userconfig: Option<String>,
    pub globalconfig: Option<String>,
    pub node_linker: Option<String>,
    pub package_import_method: Option<String>,
    pub store_dir: Option<PathBuf>,
    pub preid: Option<String>,
    pub no_git_tag: bool,
    pub ignore_scripts: bool,
    pub allow_same_version: bool,
    pub save_dev: bool,
    pub save_optional: bool,
    pub save_exact: bool,
    pub no_save: bool,
    pub lock_only: bool,
    pub omit: Option<String>,
    pub production: bool,
    pub if_present: bool,
    pub yes: bool,
    pub exec_packages: Vec<String>,
    pub call: Option<String>,
    pub passthrough: Vec<String>,
    pub legacy_peer_deps: Option<bool>,
    pub strict_peer_deps: bool,
    pub force: bool,
    pub offline: bool,
    pub latest: bool,
    pub plain: bool,
    pub global: bool,
    pub engine_strict: bool,
    pub engine: Option<crate::engine::Engine>,
    pub workspaces: bool,
    pub workspace: Vec<String>,
    pub trust: Vec<String>,
    pub parallel: bool,
    pub topological: bool,
    pub concurrency: Option<usize>,
    pub audit_level: Option<String>,
    pub auth_type: Option<String>,
    pub scope: Option<String>,
    pub otp: Option<String>,
    pub tag: Option<String>,
    pub access: Option<String>,
    pub dry_run: bool,
    pub pack_destination: Option<PathBuf>,
}

const COMMANDS: &[&str] = &[
    "ls",
    "fund",
    "version",
    "upgrade",
    "view",
    "get",
    "cache",
    "install",
    "uninstall",
    "ci",
    "exec",
    "init",
    "create",
    "outdated",
    "update",
    "prune",
    "run",
    "alias",
    "explain",
    "rebuild",
    "audit",
    "login",
    "adduser",
    "logout",
    "whoami",
    "pack",
    "publish",
    "dist-tag",
];

const HELP: &str = "tnpm - A fast, small npm-compatible package manager\n\nUsage: tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]\n\nCommands:\n  ls, fund, version, upgrade, view, get, cache\n  install (alias: i, add)\n  uninstall (alias: remove, rm)\n  exec (alias: x)\n  explain (alias: why), rebuild, audit\n  ci, init\n  create\n  alias create, alias delete\n  outdated, update, prune, run\n\nOptions:\n  --json  --no-cache  --prefix <PATH>  --registry <URL>\n  --global, -g  --workspace, -w <NAME|PATH>  --workspaces\n  --engine <node|bun>  --engine-strict  --trust <PACKAGE>\n  --parallel  --topological  --concurrency <N>  --audit-level <LEVEL>\n  --userconfig <PATH>  --globalconfig <PATH>  --latest
  --node-linker <hoisted|isolated>  --store-dir <PATH>\n  --package-import-method <auto|hardlink|copy|clone-or-copy>\n  --all, -a  --depth <N>  --preid <ID>  --no-git-tag-version\n  --allow-same-version  --ignore-scripts  --legacy-peer-deps\n  --no-legacy-peer-deps  --strict-peer-deps  --force, -f\n  --offline  --save-dev, -D  --save-optional, -O\n  --save-exact, -E  --no-save  --save, -S\n  --package-lock-only  --omit <TYPES>  --production  --if-present\n  --yes, -y  --call, -c <COMMAND>  --package, -p <PACKAGE>  --plain\n  -h, --help  -V, --version\n";

const PUBLISH_HELP: &str = "\nAuthentication and publication:\n  login, adduser, logout, whoami\n  pack [DIRECTORY], publish [DIRECTORY]\n  dist-tag <ls [PACKAGE]|add PACKAGE@VERSION [TAG]|rm PACKAGE TAG>\n  --auth-type <web|legacy>  --scope <SCOPE>  --otp <CODE>\n  --tag <TAG>  --access <public|restricted>  --dry-run\n  --pack-destination <PATH>\n";

/// Parse tnpm options until an operand starts a script or executable's arguments.
pub fn parse(
    args: impl IntoIterator<Item = String>,
    npm_invocation: bool,
) -> anyhow::Result<Option<Options>> {
    use anyhow::{Context, bail};
    let raw: Vec<String> = args.into_iter().collect();
    let mut options = Options::default();
    let mut i = 0;
    while i < raw.len() {
        let arg = &raw[i];
        if arg == "--" {
            options.passthrough.extend_from_slice(&raw[i + 1..]);
            break;
        }
        if arg.starts_with('-') && arg != "-" {
            let (name, inline) = arg
                .split_once('=')
                .map_or((arg.as_str(), None), |(n, v)| (n, Some(v)));
            let takes_value = matches!(
                name,
                "--prefix"
                    | "--registry"
                    | "--userconfig"
                    | "--globalconfig"
                    | "--node-linker"
                    | "--engine"
                    | "--package-import-method"
                    | "--store-dir"
                    | "--depth"
                    | "--preid"
                    | "--omit"
                    | "--call"
                    | "-c"
                    | "--package"
                    | "-p"
                    | "--workspace"
                    | "-w"
                    | "--trust"
                    | "--concurrency"
                    | "--audit-level"
                    | "--auth-type"
                    | "--scope"
                    | "--otp"
                    | "--tag"
                    | "--access"
                    | "--pack-destination"
            );
            let value = if takes_value {
                Some(if let Some(value) = inline {
                    value.to_owned()
                } else {
                    i += 1;
                    raw.get(i)
                        .with_context(|| format!("{name} requires a value"))?
                        .clone()
                })
            } else {
                if inline.is_some() {
                    bail!("{name} does not take a value");
                }
                None
            };
            match name {
                "--help" | "-h" => {
                    print!("{HELP}{PUBLISH_HELP}");
                    return Ok(None);
                }
                "--version" | "-V" => {
                    println!("{}", env!("CARGO_PKG_VERSION"));
                    if npm_invocation {
                        print_npm_compatibility_note();
                    }
                    return Ok(None);
                }
                "--json" => options.json = true,
                "--no-cache" => options.no_cache = true,
                "--prefix" => options.prefix = value.map(PathBuf::from),
                "--registry" => options.registry = value,
                "--userconfig" => options.userconfig = value,
                "--globalconfig" => options.globalconfig = value,
                "--node-linker" => options.node_linker = value,
                "--package-import-method" => options.package_import_method = value,
                "--store-dir" => options.store_dir = value.map(PathBuf::from),
                "--auth-type" => options.auth_type = value,
                "--scope" => options.scope = value,
                "--otp" => options.otp = value,
                "--tag" => options.tag = value,
                "--access" => options.access = value,
                "--dry-run" => options.dry_run = true,
                "--pack-destination" => options.pack_destination = value.map(PathBuf::from),
                "--all" | "-a" if matches!(options.command.as_str(), "ls" | "prune") => {
                    options.all = true
                }
                "--depth" if options.command == "ls" => {
                    options.depth = Some(
                        value
                            .context("--depth requires a value")?
                            .parse()
                            .context("invalid --depth")?,
                    )
                }
                "--preid" if options.command == "version" => options.preid = value,
                "--no-git-tag-version" if options.command == "version" => options.no_git_tag = true,
                "--allow-same-version" if options.command == "version" => {
                    options.allow_same_version = true
                }
                "--latest" if options.command == "update" => options.latest = true,
                "--plain" if options.command == "outdated" => options.plain = true,
                "--ignore-scripts" => options.ignore_scripts = true,
                "--legacy-peer-deps" => options.legacy_peer_deps = Some(true),
                "--no-legacy-peer-deps" => options.legacy_peer_deps = Some(false),
                "--strict-peer-deps" => options.strict_peer_deps = true,
                "--force" | "-f" => options.force = true,
                "--offline" => options.offline = true,
                "--global" | "-g" => options.global = true,
                "--engine-strict" => options.engine_strict = true,
                "--engine" => {
                    options.engine = Some(crate::engine::Engine::parse(
                        &value.context("--engine requires a value")?,
                    )?);
                }
                "--workspaces" => options.workspaces = true,
                "--workspace" | "-w" => options
                    .workspace
                    .push(value.context("--workspace requires a value")?),
                "--trust" => options
                    .trust
                    .push(value.context("--trust requires a value")?),
                "--parallel" if options.command == "run" => options.parallel = true,
                "--topological" if options.command == "run" => options.topological = true,
                "--concurrency" if options.command == "run" => {
                    let count = value
                        .context("--concurrency requires a value")?
                        .parse::<usize>()
                        .context("invalid --concurrency")?;
                    if count == 0 {
                        bail!("--concurrency must be greater than zero");
                    }
                    options.concurrency = Some(count);
                    options.parallel = true;
                }
                "--audit-level" if options.command == "audit" => options.audit_level = value,
                "--save-dev" | "-D" => options.save_dev = true,
                "--save-optional" | "-O" => options.save_optional = true,
                "--save-exact" | "-E" => options.save_exact = true,
                "--no-save" => options.no_save = true,
                "--save" | "-S" => {}
                "--package-lock-only" => options.lock_only = true,
                "--omit" => options.omit = value,
                "--production" => options.production = true,
                "--if-present" => options.if_present = true,
                "--yes" | "-y" => options.yes = true,
                "--call" | "-c" => options.call = value,
                "--package" | "-p" => options
                    .exec_packages
                    .push(value.context("--package requires a value")?),
                _ => bail!("unknown option: {name}"),
            }
        } else if options.command.is_empty() {
            let canonical = COMMAND_ALIASES.get(arg.as_str()).copied().unwrap_or(arg);
            if COMMANDS.contains(&canonical) {
                options.command = canonical.to_owned();
            } else {
                options.command = "run".into();
                options.arguments.push(arg.clone());
                let tail = &raw[i + 1..];
                options
                    .passthrough
                    .extend_from_slice(tail.strip_prefix(&["--".to_owned()]).unwrap_or(tail));
                break;
            }
        } else {
            options.arguments.push(arg.clone());
            if matches!(options.command.as_str(), "run" | "exec" | "create") {
                let tail = &raw[i + 1..];
                options
                    .passthrough
                    .extend_from_slice(tail.strip_prefix(&["--".to_owned()]).unwrap_or(tail));
                break;
            }
        }
        i += 1;
    }
    if options.command.is_empty() {
        if !options.passthrough.is_empty() {
            bail!("missing command");
        }
        print!("{HELP}{PUBLISH_HELP}");
        return Ok(None);
    }
    if options.command == "version" && options.arguments.len() > 1 {
        bail!("version accepts at most one version or release type");
    }
    if matches!(
        options.command.as_str(),
        "login" | "adduser" | "logout" | "whoami"
    ) && (!options.arguments.is_empty() || !options.passthrough.is_empty())
    {
        bail!("{} does not accept arguments", options.command);
    }
    if matches!(options.command.as_str(), "pack" | "publish")
        && (options.arguments.len() > 1 || !options.passthrough.is_empty())
    {
        bail!("{} accepts at most one local directory", options.command);
    }
    if options
        .auth_type
        .as_deref()
        .is_some_and(|v| !matches!(v, "web" | "legacy"))
    {
        bail!("--auth-type must be web or legacy");
    }
    if options
        .access
        .as_deref()
        .is_some_and(|v| !matches!(v, "public" | "restricted"))
    {
        bail!("--access must be public or restricted");
    }
    if options
        .node_linker
        .as_deref()
        .is_some_and(|s| !matches!(s, "hoisted" | "isolated"))
    {
        bail!("--node-linker must be hoisted or isolated");
    }
    if options
        .package_import_method
        .as_deref()
        .is_some_and(|s| !matches!(s, "auto" | "hardlink" | "copy" | "clone-or-copy"))
    {
        bail!("--package-import-method must be auto, hardlink, copy or clone-or-copy");
    }
    if let Some(scope) = &options.scope {
        let scope = scope.strip_prefix('@').unwrap_or(scope);
        if !crate::lockfile::valid_name(&format!("@{scope}/package")) || scope.contains('/') {
            bail!("invalid --scope");
        }
    }
    if options.command == "alias"
        && (options.arguments.len() != 1
            || !matches!(options.arguments[0].as_str(), "create" | "delete")
            || !options.passthrough.is_empty())
    {
        bail!("usage: tnpm alias <create|delete>");
    }
    if options.command == "upgrade"
        && (!options.arguments.is_empty() || !options.passthrough.is_empty())
    {
        bail!("upgrade does not accept arguments");
    }
    if options.command == "init" {
        options.arguments.append(&mut options.passthrough);
    }
    if options.command == "init" && options.arguments.len() > 1 {
        bail!("init accepts at most one path; use create NAME to run an initializer");
    }
    if options.command == "create" && options.arguments.is_empty() {
        bail!("create requires an initializer name");
    }
    if options.command == "fund" && !options.arguments.is_empty() {
        bail!("fund currently lists all funding URLs; package/browser selection is not supported");
    }
    if options.command == "explain" && options.arguments.is_empty() {
        bail!("explain requires a package name, name@range, or node_modules path");
    }
    if options.command == "audit"
        && (!options.arguments.is_empty() || !options.passthrough.is_empty())
    {
        bail!("audit does not accept arguments; automatic fixes are not supported");
    }
    if (options.parallel || options.topological)
        && !options.workspaces
        && options.workspace.is_empty()
    {
        bail!("--parallel/--topological require --workspaces or --workspace");
    }
    for name in &options.trust {
        if !crate::lockfile::valid_name(name) {
            bail!("invalid trusted package name: {name}");
        }
    }
    Ok(Some(options))
}

pub(crate) fn print_npm_compatibility_note() {
    eprintln!("tnpm: npm-compatible for supported commands (not a full npm replacement)");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn options(args: &[&str]) -> Options {
        parse(args.iter().map(|s| (*s).to_owned()), false)
            .unwrap()
            .unwrap()
    }
    #[test]
    fn script_and_binary_flags_are_not_cli_flags() {
        let o = options(&["run", "test", "--json", "--version", "--help"]);
        assert!(!o.json);
        assert_eq!(o.passthrough, ["--json", "--version", "--help"]);
        let o = options(&[
            "--prefix",
            "run",
            "x",
            "--package",
            "foo",
            "--",
            "foo",
            "--help",
        ]);
        assert_eq!(o.command, "exec");
        assert_eq!(o.exec_packages, ["foo"]);
        assert_eq!(o.passthrough, ["foo", "--help"]);
    }

    #[test]
    fn aliases_select_canonical_commands() {
        for (alias, command) in [
            ("i", "install"),
            ("add", "install"),
            ("remove", "uninstall"),
            ("rm", "uninstall"),
            ("x", "exec"),
            ("why", "explain"),
        ] {
            let args = if alias == "why" {
                vec![alias, "react"]
            } else {
                vec![alias]
            };
            assert_eq!(options(&args).command, command);
        }
        let o = options(&["init", "-y"]);
        assert_eq!(o.command, "init");
        assert!(o.yes);
    }

    #[test]
    fn alias_lookup_is_exact_and_case_sensitive() {
        for name in ["I", "Create", "rm-extra", "install", "unknown", ""] {
            assert!(COMMAND_ALIASES.get(name).is_none(), "{name}");
        }
        assert_eq!(options(&["install"]).command, "install");
    }

    #[test]
    fn cache_rm_is_an_operand_not_the_uninstall_alias() {
        let o = options(&["cache", "rm", "--json"]);
        assert_eq!(o.command, "cache");
        assert_eq!(o.arguments, ["rm"]);
        assert!(o.json);
        assert!(options(&["cache"]).arguments.is_empty());
    }

    #[test]
    fn authentication_and_publication_options_are_parsed_without_script_fallback() {
        let o = options(&[
            "login",
            "--auth-type=legacy",
            "--scope=@team",
            "--otp",
            "123456",
        ]);
        assert_eq!(o.command, "login");
        assert_eq!(o.auth_type.as_deref(), Some("legacy"));
        assert_eq!(o.scope.as_deref(), Some("@team"));
        assert_eq!(o.otp.as_deref(), Some("123456"));
        let o = options(&[
            "publish",
            "./package",
            "--tag=beta",
            "--access=public",
            "--dry-run",
        ]);
        assert_eq!(o.command, "publish");
        assert_eq!(o.arguments, ["./package"]);
        assert!(o.dry_run);
        for args in [
            vec!["login", "extra"],
            vec!["login", "--auth-type=unknown"],
            vec!["login", "--scope=@@team"],
            vec!["publish", "--access=unknown"],
            vec!["pack", "one", "two"],
        ] {
            assert!(
                parse(args.iter().map(|s| (*s).to_owned()), false).is_err(),
                "{args:?}"
            );
        }
    }

    #[test]
    fn update_latest_is_a_flag_not_a_package_filter() {
        let o = options(&["update", "--latest"]);
        assert!(o.latest);
        assert!(o.arguments.is_empty());
        let o = options(&["update", "@scope/package", "--latest", "--force"]);
        assert!(o.latest);
        assert!(o.force);
        assert_eq!(o.arguments, ["@scope/package"]);
    }

    #[test]
    fn initializer_arguments_are_forwarded_unchanged() {
        {
            let command = "create";
            let o = options(&[
                "--prefix",
                "project",
                command,
                "--no-cache",
                "vite@latest",
                "my-app",
                "--template",
                "react",
                "--json",
                "--help",
                "--version",
            ]);
            assert_eq!(o.command, "create");
            assert_eq!(o.prefix, Some(PathBuf::from("project")));
            assert!(o.no_cache);
            assert!(!o.json);
            assert_eq!(o.arguments, ["vite@latest"]);
            assert_eq!(
                o.passthrough,
                [
                    "my-app",
                    "--template",
                    "react",
                    "--json",
                    "--help",
                    "--version"
                ]
            );

            let o = options(&[command, "vite", "--", "my-app", "--template", "react"]);
            assert_eq!(o.arguments, ["vite"]);
            assert_eq!(o.passthrough, ["my-app", "--template", "react"]);
        }
    }

    #[test]
    fn init_operand_is_a_path_and_flags_are_not_forwarded() {
        let o = options(&["init", "vite", "--json", "-y"]);
        assert_eq!(o.command, "init");
        assert_eq!(o.arguments, ["vite"]);
        assert!(o.json && o.yes);
        assert!(o.passthrough.is_empty());
        let o = options(&["outdated", "--plain"]);
        assert!(o.plain);
    }
}
