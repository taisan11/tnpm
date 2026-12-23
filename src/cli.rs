use std::path::PathBuf;

static COMMAND_ALIASES: phf::Map<&'static str, &'static str> = phf::phf_map! {
    "i" | "add" | "in" | "ins" | "inst" | "insta" | "instal" | "isnt" | "isnta" | "isntal" | "isntall" => "install",
    "remove" | "rm" | "unlink" | "r" | "un" => "uninstall",
    "x" => "exec",
    "why" => "explain",
    "u" | "up" | "udpate" => "update",
    "rb" => "rebuild",
    "list" => "ls",
    "info" | "show" | "v" => "view",
    "run-script" => "run",
    "clean-install" | "ic" | "install-clean" | "isntall-clean" => "ci",
    "dist-tags" => "dist-tag",
};

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub command: String,
    pub arguments: Vec<String>,
    pub json: bool,
    pub no_cache: bool,
    pub all: bool,
    pub depth: Option<usize>,
    pub registry: Option<String>,
    pub userconfig: Option<String>,
    pub globalconfig: Option<String>,
    pub prefix: Option<PathBuf>,
    pub node_linker: Option<String>,
    pub package_import_method: Option<String>,
    pub store_dir: Option<PathBuf>,
    pub preid: Option<String>,
    pub no_git_tag: bool,
    pub ignore_scripts: bool,
    pub allow_same_version: bool,
    pub save_dev: bool,
    pub save_optional: bool,
    pub save_prod: bool,
    pub save_exact: bool,
    pub no_save: bool,
    pub lock_only: bool,
    pub omit: Option<String>,
    pub include: Option<String>,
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
    pub no_workspaces: bool,
    pub workspace: Vec<String>,
    pub filter: Vec<String>,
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
    pub loglevel: Option<String>,
    pub color: Option<bool>,
    pub config: Vec<(String, String)>,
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
    "verify",
];

const HELP: &str = "tnpm - A fast, small npm-compatible package manager\n\nUsage: tnpm [OPTIONS] <COMMAND|SCRIPT> [ARGS...]\n\nCommands:\n  ls (alias: list), fund, version, upgrade, view (alias: info, show, v), get, cache\n  install (alias: i, add)\n  uninstall (alias: remove, rm)\n  exec (alias: x)\n  explain (alias: why), rebuild (alias: rb), audit\n  ci (alias: clean-install, ic), init\n  create\n  alias create, alias delete\n  outdated, update (alias: u, up), prune, run (alias: run-script)\n  dist-tag (alias: dist-tags)\n  more aliases: in, inst, un, r, u, up, rb, list, info, show, v, ic, clean-install\n\nOptions:\n  --json  --no-cache  --registry <URL>  --prefix <PATH>\n  --global, -g  --workspace, -w <NAME|PATH>  --workspaces, -r  --no-workspaces
  --filter, -F <SELECTOR>  --minimum-release-age <MINUTES>
  --advisory-check <off|on|required>  --security-scanner <PACKAGE>
  --build-sandbox  --no-build-sandbox\n  --engine <node|bun>  --engine-strict  --trust <PACKAGE>\n  --parallel  --topological  --concurrency <N>  --audit-level <LEVEL>\n  --userconfig <PATH>  --globalconfig <PATH>  --latest\n  --node-linker <hoisted|isolated>  --store-dir <PATH>\n  --package-import-method <auto|hardlink|copy|clone-or-copy>\n  --all, -a  --depth <N>  --preid <ID>  --no-git-tag-version\n  --allow-same-version  --ignore-scripts  --legacy-peer-deps\n  --no-legacy-peer-deps  --strict-peer-deps  --force, -f\n  --offline  --save-dev, -D  --save-optional, -O  --save-prod, -P\n  --save-exact, -E  --no-save  --save, -S\n  --package-lock-only  --omit <TYPES>  --include <TYPES>  --only <prod|dev>\n  --production  --if-present  --no-audit  --no-fund  --no-progress\n  --silent, -s  --quiet, -q  --loglevel <LEVEL>  --color[=auto|always|never]\n  --yes, -y  --call, -c <COMMAND>  --package, -p <PACKAGE>  --plain\n  -h, --help  -V, --version, -v\n";

const PUBLISH_HELP: &str = "\nAuthentication and publication:\n  login, adduser, logout, whoami\n  pack [DIRECTORY], publish [DIRECTORY]\n  dist-tag <ls [PACKAGE]|add PACKAGE@VERSION [TAG]|rm PACKAGE TAG>\n  --auth-type <web|legacy>  --scope <SCOPE>  --otp <CODE>\n  --tag <TAG>  --access <public|restricted>  --dry-run\n  --pack-destination <PATH>\n";

fn boolean(name: &str, inline: Option<&str>, default: bool) -> anyhow::Result<bool> {
    match inline {
        None => Ok(default),
        Some("true") => Ok(true),
        Some("false") => Ok(false),
        Some(value) => anyhow::bail!("{name} expects true or false, got {value:?}"),
    }
}

fn color_value(name: &str, inline: Option<&str>) -> anyhow::Result<Option<bool>> {
    match inline {
        None | Some("true" | "always") => Ok(Some(true)),
        Some("false" | "never") => Ok(Some(false)),
        Some("auto") => Ok(None),
        Some(value) => anyhow::bail!("{name} expects always, never or auto, got {value:?}"),
    }
}

fn append_types(target: &mut Option<String>, value: &str, name: &str) -> anyhow::Result<()> {
    let mut parts = Vec::new();
    for part in value.split(',') {
        let part = part.trim();
        if !matches!(part, "dev" | "optional" | "peer" | "prod") {
            anyhow::bail!("{name} must be dev, optional, peer or prod");
        }
        if !parts.contains(&part) {
            parts.push(part);
        }
    }
    if parts.is_empty() {
        anyhow::bail!("{name} requires a dependency type");
    }
    if let Some(existing) = target.as_mut() {
        if !existing.is_empty() {
            existing.push(',');
        }
        existing.push_str(&parts.join(","));
    } else {
        *target = Some(parts.join(","));
    }
    Ok(())
}

/// Parse tnpm options until an operand starts a script or executable's arguments.
pub fn parse(args: impl IntoIterator<Item = String>) -> anyhow::Result<Option<Options>> {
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
            if let Some(key) = name.strip_prefix("--").filter(|key| key.contains(':')) {
                if key.is_empty() || key.chars().any(char::is_whitespace) {
                    bail!("invalid config option: {name}");
                }
                let value = if let Some(value) = inline {
                    value.to_owned()
                } else {
                    i += 1;
                    raw.get(i)
                        .with_context(|| format!("{name} requires a value"))?
                        .clone()
                };
                options.config.push((key.to_owned(), value));
                i += 1;
                continue;
            }
            let takes_value = matches!(
                name,
                "--registry"
                    | "--userconfig"
                    | "--globalconfig"
                    | "--prefix"
                    | "--node-linker"
                    | "--engine"
                    | "--package-import-method"
                    | "--store-dir"
                    | "--depth"
                    | "--preid"
                    | "--omit"
                    | "--include"
                    | "--only"
                    | "--install-strategy"
                    | "--call"
                    | "-c"
                    | "--package"
                    | "-p"
                    | "--workspace"
                    | "-w"
                    | "--filter"
                    | "-F"
                    | "--minimum-release-age"
                    | "--advisory-check"
                    | "--advisory-url"
                    | "--security-scanner"
                    | "--trust"
                    | "--concurrency"
                    | "--audit-level"
                    | "--auth-type"
                    | "--scope"
                    | "--otp"
                    | "--tag"
                    | "--access"
                    | "--pack-destination"
                    | "--loglevel"
                    | "--save-prefix"
                    | "--cache"
                    | "--script-shell"
                    | "--cafile"
                    | "--certfile"
                    | "--keyfile"
                    | "--node-options"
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
                None
            };
            match name {
                "--help" | "-h" => {
                    print!("{HELP}{PUBLISH_HELP}");
                    return Ok(None);
                }
                "--version" | "-V" | "-v" => {
                    println!("{}", env!("CARGO_PKG_VERSION"));
                    return Ok(None);
                }
                "--json" => options.json = boolean(name, inline, true)?,
                "--no-json" => options.json = !boolean(name, inline, true)?,
                "--no-cache" => options.no_cache = boolean(name, inline, true)?,
                "--registry" => options.registry = value,
                "--userconfig" => options.userconfig = value,
                "--globalconfig" => options.globalconfig = value,
                "--prefix" => options.prefix = value.map(PathBuf::from),
                "--node-linker" => options.node_linker = value,
                "--install-strategy" => {
                    options.node_linker = Some(match value.as_deref() {
                        Some("hoisted") => "hoisted".into(),
                        Some("nested" | "shallow" | "linked") => "isolated".into(),
                        _ => bail!("--install-strategy must be hoisted, nested, shallow or linked"),
                    });
                }
                "--package-import-method" => options.package_import_method = value,
                "--store-dir" => options.store_dir = value.map(PathBuf::from),
                "--auth-type" => options.auth_type = value,
                "--scope" => options.scope = value,
                "--otp" => options.otp = value,
                "--tag" => options.tag = value,
                "--access" => options.access = value,
                "--dry-run" => options.dry_run = boolean(name, inline, true)?,
                "--no-dry-run" => options.dry_run = !boolean(name, inline, true)?,
                "--pack-destination" => options.pack_destination = value.map(PathBuf::from),
                "--all" | "-a" if matches!(options.command.as_str(), "ls" | "prune") => {
                    options.all = boolean(name, inline, true)?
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
                "--no-git-tag-version" if options.command == "version" => {
                    options.no_git_tag = boolean(name, inline, true)?
                }
                "--git-tag-version" if options.command == "version" => {
                    options.no_git_tag = !boolean(name, inline, true)?
                }
                "--allow-same-version" if options.command == "version" => {
                    options.allow_same_version = boolean(name, inline, true)?
                }
                "--latest" if options.command == "update" => {
                    options.latest = boolean(name, inline, true)?
                }
                "--plain" if options.command == "outdated" => {
                    options.plain = boolean(name, inline, true)?
                }
                "--ignore-scripts" => options.ignore_scripts = boolean(name, inline, true)?,
                "--no-ignore-scripts" => options.ignore_scripts = !boolean(name, inline, true)?,
                "--legacy-peer-deps" => {
                    options.legacy_peer_deps = Some(boolean(name, inline, true)?)
                }
                "--no-legacy-peer-deps" => {
                    options.legacy_peer_deps = Some(!boolean(name, inline, true)?)
                }
                "--strict-peer-deps" => options.strict_peer_deps = boolean(name, inline, true)?,
                "--no-strict-peer-deps" => options.strict_peer_deps = !boolean(name, inline, true)?,
                "--force" | "-f" => options.force = boolean(name, inline, true)?,
                "--no-force" => options.force = !boolean(name, inline, true)?,
                "--offline" => options.offline = boolean(name, inline, true)?,
                "--no-offline" => options.offline = !boolean(name, inline, true)?,
                "--global" | "-g" => options.global = boolean(name, inline, true)?,
                "--no-global" => options.global = !boolean(name, inline, true)?,
                "--engine-strict" => options.engine_strict = boolean(name, inline, true)?,
                "--no-engine-strict" => options.engine_strict = !boolean(name, inline, true)?,
                "--engine" => {
                    options.engine = Some(crate::engine::Engine::parse(
                        &value.context("--engine requires a value")?,
                    )?);
                }
                "--workspaces" => {
                    let enabled = boolean(name, inline, true)?;
                    options.workspaces = enabled;
                    options.no_workspaces = !enabled;
                }
                "--no-workspaces" => {
                    let disabled = boolean(name, inline, true)?;
                    options.no_workspaces = disabled;
                    if disabled {
                        options.workspaces = false;
                    }
                }
                "--workspace" | "-w" => options
                    .workspace
                    .push(value.context("--workspace requires a value")?),
                "--filter" | "-F" => options
                    .filter
                    .push(value.context("--filter requires a value")?),
                "--recursive" | "-r" => {
                    let enabled = boolean(name, inline, true)?;
                    options.workspaces = enabled;
                    options.no_workspaces = !enabled;
                }
                "--minimum-release-age"
                | "--advisory-check"
                | "--advisory-url"
                | "--security-scanner" => {
                    options.config.push((
                        name.trim_start_matches("--").into(),
                        value.context("option requires a value")?,
                    ));
                }
                "--build-sandbox" | "--sandbox-builds" => {
                    let enabled = boolean(name, inline, true)?;
                    options
                        .config
                        .push(("build-sandbox".into(), enabled.to_string()));
                }
                "--no-build-sandbox" | "--no-sandbox-builds" => {
                    let enabled = boolean(name, inline, true)?;
                    options
                        .config
                        .push(("build-sandbox".into(), (!enabled).to_string()));
                }
                "--trust" => options
                    .trust
                    .push(value.context("--trust requires a value")?),
                "--parallel" if options.command == "run" => {
                    options.parallel = boolean(name, inline, true)?
                }
                "--topological" if options.command == "run" => {
                    options.topological = boolean(name, inline, true)?
                }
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
                "--save-dev" | "-D" => {
                    let enabled = boolean(name, inline, true)?;
                    options.save_dev = enabled;
                    if enabled {
                        options.save_prod = false;
                    }
                }
                "--no-save-dev" => options.save_dev = !boolean(name, inline, true)?,
                "--save-optional" | "-O" => {
                    let enabled = boolean(name, inline, true)?;
                    options.save_optional = enabled;
                    if enabled {
                        options.save_prod = false;
                    }
                }
                "--no-save-optional" => options.save_optional = !boolean(name, inline, true)?,
                "--save-prod" | "-P" => {
                    let enabled = boolean(name, inline, true)?;
                    options.save_prod = enabled;
                    if enabled {
                        options.save_dev = false;
                        options.save_optional = false;
                    }
                }
                "--save-exact" | "-E" => options.save_exact = boolean(name, inline, true)?,
                "--no-save-exact" => options.save_exact = !boolean(name, inline, true)?,
                "--no-save" => options.no_save = boolean(name, inline, true)?,
                "--save" | "-S" => options.no_save = !boolean(name, inline, true)?,
                "--package-lock-only" => options.lock_only = boolean(name, inline, true)?,
                "--no-package-lock-only" => options.lock_only = !boolean(name, inline, true)?,
                "--omit" => append_types(
                    &mut options.omit,
                    &value.context("--omit requires a value")?,
                    "--omit",
                )?,
                "--include" => append_types(
                    &mut options.include,
                    &value.context("--include requires a value")?,
                    "--include",
                )?,
                "--only" => match value.as_deref() {
                    Some("prod" | "production") => {
                        append_types(&mut options.omit, "dev,optional,peer", "--only")?;
                    }
                    Some("dev" | "development") => {
                        append_types(&mut options.omit, "prod,optional,peer", "--only")?;
                    }
                    _ => bail!("--only must be prod or dev"),
                },
                "--production" => options.production = boolean(name, inline, true)?,
                "--no-production" => options.production = !boolean(name, inline, true)?,
                "--if-present" => options.if_present = boolean(name, inline, true)?,
                "--yes" | "-y" => options.yes = boolean(name, inline, true)?,
                "--call" | "-c" => options.call = value,
                "--package" | "-p" => options
                    .exec_packages
                    .push(value.context("--package requires a value")?),
                "--loglevel" => options.loglevel = value,
                "--silent" | "-s" => {
                    options.loglevel = boolean(name, inline, true)?.then(|| "silent".into());
                }
                "--quiet" | "-q" => {
                    options.loglevel = boolean(name, inline, true)?.then(|| "warn".into());
                }
                "--verbose" => {
                    options.loglevel = boolean(name, inline, true)?.then(|| "verbose".into());
                }
                "--color" => options.color = color_value(name, inline)?,
                "--no-color" => options.color = Some(!boolean(name, inline, true)?),
                "--audit" | "--no-audit" => {
                    let enabled = if name == "--audit" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options.config.push(("audit".into(), enabled.to_string()));
                }
                "--fund" | "--no-fund" => {
                    let enabled = if name == "--fund" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options.config.push(("fund".into(), enabled.to_string()));
                }
                "--progress" | "--no-progress" => {
                    let enabled = if name == "--progress" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("progress".into(), enabled.to_string()));
                }
                "--package-lock" | "--no-package-lock" => {
                    let enabled = if name == "--package-lock" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("package-lock".into(), enabled.to_string()));
                }
                "--foreground-scripts" | "--no-foreground-scripts" => {
                    let enabled = if name == "--foreground-scripts" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("foreground-scripts".into(), enabled.to_string()));
                }
                "--bin-links" | "--no-bin-links" => {
                    let enabled = if name == "--bin-links" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("bin-links".into(), enabled.to_string()));
                }
                "--install-links" | "--no-install-links" => {
                    let enabled = if name == "--install-links" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("install-links".into(), enabled.to_string()));
                }
                "--no-optional" => append_types(&mut options.omit, "optional", "--no-optional")?,
                "--provenance" | "--no-provenance" => {
                    let enabled = if name == "--provenance" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("provenance".into(), enabled.to_string()));
                }
                "--prefer-offline" | "--no-prefer-offline" => {
                    let enabled = if name == "--prefer-offline" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("prefer-offline".into(), enabled.to_string()));
                }
                "--prefer-online" | "--no-prefer-online" => {
                    let enabled = if name == "--prefer-online" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("prefer-online".into(), enabled.to_string()));
                }
                "--update-notifier" | "--no-update-notifier" => {
                    let enabled = if name == "--update-notifier" {
                        boolean(name, inline, true)?
                    } else {
                        !boolean(name, inline, true)?
                    };
                    options
                        .config
                        .push(("update-notifier".into(), enabled.to_string()));
                }
                "--save-prefix" | "--cache" | "--script-shell" | "--cafile" | "--certfile"
                | "--keyfile" | "--node-options" => {
                    let key = name.trim_start_matches("--");
                    options
                        .config
                        .push((key.into(), value.context("option requires a value")?));
                }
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
    if let Some(level) = options.loglevel.as_deref()
        && !matches!(
            level,
            "silent" | "error" | "warn" | "notice" | "http" | "info" | "verbose" | "silly"
        )
    {
        bail!("--loglevel must be silent, error, warn, notice, http, info, verbose or silly");
    }
    if options.no_workspaces && !options.workspace.is_empty() {
        bail!("--no-workspaces cannot be combined with --workspace");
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
    if options.command == "verify"
        && (!options.arguments.is_empty() || !options.passthrough.is_empty())
    {
        bail!("verify does not accept arguments");
    }
    if !options.filter.is_empty() && !options.workspaces && options.workspace.is_empty() {
        options.workspaces = true;
    }
    if options.no_workspaces && !options.filter.is_empty() {
        bail!("--no-workspaces cannot be combined with --filter");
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

#[cfg(test)]
mod tests {
    use super::*;
    fn options(args: &[&str]) -> Options {
        parse(args.iter().map(|s| (*s).to_owned()))
            .unwrap()
            .unwrap()
    }
    #[test]
    fn script_and_binary_flags_are_not_cli_flags() {
        let o = options(&["run", "test", "--json", "--version", "--help"]);
        assert!(!o.json);
        assert_eq!(o.passthrough, ["--json", "--version", "--help"]);
        let o = options(&["x", "--package", "foo", "--", "foo", "--help"]);
        assert_eq!(o.command, "exec");
        assert_eq!(o.exec_packages, ["foo"]);
        assert_eq!(o.passthrough, ["foo", "--help"]);
        let o = options(&["install", "--prefix", "project"]);
        assert_eq!(o.prefix.as_deref(), Some(std::path::Path::new("project")));
        assert!(
            parse(
                ["install", "--definitely-unknown"]
                    .into_iter()
                    .map(str::to_owned)
            )
            .is_err()
        );
    }

    #[test]
    fn aliases_select_canonical_commands() {
        for (alias, command) in [
            ("i", "install"),
            ("add", "install"),
            ("remove", "uninstall"),
            ("rm", "uninstall"),
            ("un", "uninstall"),
            ("r", "uninstall"),
            ("x", "exec"),
            ("why", "explain"),
            ("in", "install"),
            ("inst", "install"),
            ("up", "update"),
            ("u", "update"),
            ("rb", "rebuild"),
            ("list", "ls"),
            ("info", "view"),
            ("show", "view"),
            ("v", "view"),
            ("run-script", "run"),
            ("ic", "ci"),
            ("clean-install", "ci"),
            ("dist-tags", "dist-tag"),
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
    fn version_short_flag_is_supported_without_confusing_view_alias() {
        for flag in ["--version", "-V", "-v"] {
            assert!(
                parse([flag.to_owned()].into_iter()).unwrap().is_none(),
                "{flag}"
            );
        }
        assert_eq!(options(&["v", "app"]).command, "view");
        assert!(
            parse(["-v".to_owned(), "view".to_owned(), "app".to_owned()])
                .unwrap()
                .is_none()
        );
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
                parse(args.iter().map(|s| (*s).to_owned())).is_err(),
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
                "--no-cache",
                command,
                "vite@latest",
                "my-app",
                "--template",
                "react",
                "--json",
                "--help",
                "--version",
            ]);
            assert_eq!(o.command, "create");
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
    fn npm_boolean_values_negations_and_compat_flags_parse() {
        let o = options(&[
            "install",
            "--ignore-scripts=false",
            "--production=true",
            "--no-save",
            "--no-audit",
            "--no-fund",
            "--no-progress",
            "--package-lock=false",
            "--foreground-scripts=false",
            "--bin-links=true",
            "--install-links=false",
            "--silent",
        ]);
        assert!(!o.ignore_scripts);
        assert!(o.production);
        assert!(o.no_save);
        assert_eq!(o.loglevel.as_deref(), Some("silent"));
        for (key, value) in [
            ("audit", "false"),
            ("fund", "false"),
            ("progress", "false"),
            ("package-lock", "false"),
            ("foreground-scripts", "false"),
            ("bin-links", "true"),
            ("install-links", "false"),
        ] {
            assert!(
                o.config.contains(&(key.to_owned(), value.to_owned())),
                "{key}={value}"
            );
        }
        let o = options(&["install", "--no-ignore-scripts", "--production=false"]);
        assert!(!o.ignore_scripts && !o.production);
        let o = options(&["install", "--ignore-scripts=true", "--no-audit=false"]);
        assert!(o.ignore_scripts);
        assert!(o.config.contains(&("audit".into(), "true".into())));
        let o = options(&[
            "install",
            "--no-optional",
            "--no-provenance",
            "--prefer-offline",
            "--no-update-notifier",
        ]);
        assert_eq!(o.omit.as_deref(), Some("optional"));
        for (key, value) in [
            ("provenance", "false"),
            ("prefer-offline", "true"),
            ("update-notifier", "false"),
        ] {
            assert!(
                o.config.contains(&(key.to_owned(), value.to_owned())),
                "{key}={value}"
            );
        }
    }

    #[test]
    fn npm_dependency_types_save_modes_and_strategies_parse() {
        let o = options(&[
            "install",
            "app",
            "--omit=dev",
            "--omit",
            "optional",
            "--include=dev",
            "--only=prod",
            "--save-prefix=~",
            "--save-prod",
            "-P",
        ]);
        assert_eq!(o.omit.as_deref(), Some("dev,optional,dev,optional,peer"));
        assert_eq!(o.include.as_deref(), Some("dev"));
        assert!(o.save_prod && !o.save_dev && !o.save_optional);
        assert!(
            o.config
                .iter()
                .any(|(key, value)| key == "save-prefix" && value == "~")
        );
        let o = options(&["install", "--install-strategy=nested"]);
        assert_eq!(o.node_linker.as_deref(), Some("isolated"));
        let o = options(&["install", "--install-strategy", "hoisted"]);
        assert_eq!(o.node_linker.as_deref(), Some("hoisted"));
        assert!(parse(["install", "--omit=unknown"].into_iter().map(str::to_owned)).is_err());
    }

    #[test]
    fn npm_color_loglevel_and_scoped_config_flags_parse() {
        let o = options(&["view", "app", "--color=never", "--loglevel=error"]);
        assert_eq!(o.color, Some(false));
        assert_eq!(o.loglevel.as_deref(), Some("error"));
        let o = options(&["--no-color", "view", "app"]);
        assert_eq!(o.color, Some(false));
        let o = options(&["--color", "view", "app"]);
        assert_eq!(o.color, Some(true));
        let o = options(&[
            "view",
            "app",
            "--@team:registry=https://team.example/",
            "--//registry.example/:_authToken=secret",
        ]);
        assert!(
            o.config
                .contains(&("@team:registry".into(), "https://team.example/".into()))
        );
        assert!(
            o.config
                .contains(&("//registry.example/:_authToken".into(), "secret".into()))
        );
        assert!(
            parse(
                ["view", "app", "--color=sometimes"]
                    .into_iter()
                    .map(str::to_owned)
            )
            .is_err()
        );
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
