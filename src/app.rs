//! Application setup and command dispatch; process exit handling stays in main.
use crate::{cli, commands, config, install};
use anyhow::{Context, Result, bail};
use std::path::Path;

const NPM_ALIAS_FLAG: &str = "--tnpm-npm-alias";

pub fn run() -> Result<()> {
    let mut profile = crate::profile::Profile::new("application");
    let (npm_invocation, args) = arguments()?;
    let Some(mut options) = cli::parse(args, npm_invocation)? else {
        return Ok(());
    };
    profile.mark("arguments_ms");
    if options.global {
        return crate::global::run(&options);
    }
    // Cache maintenance is global and must work without a project or a valid npmrc.
    if options.command == "cache" {
        return commands::cache::run(&options);
    }
    if options.command == "alias" {
        return commands::alias::run(&options);
    }
    if options.command == "upgrade" {
        return tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(commands::upgrade::run(&options));
    }
    let cwd = std::env::current_dir().context("could not determine current directory")?;
    let start = options.prefix.as_deref().unwrap_or(&cwd);
    let target = if options.command == "init" {
        options.arguments.first().map(|path| start.join(path))
    } else {
        None
    };
    let start = target.as_deref().unwrap_or(start);
    let mut root =
        if options.prefix.is_some() || matches!(options.command.as_str(), "init" | "create") {
            if start.is_absolute() {
                start.to_owned()
            } else {
                cwd.join(start)
            }
        } else {
            config::project_root(start)
        };
    if !matches!(
        options.command.as_str(),
        "init"
            | "create"
            | "exec"
            | "pack"
            | "publish"
            | "login"
            | "adduser"
            | "logout"
            | "whoami"
            | "dist-tag"
    ) {
        if let Some(workspace_root) = crate::workspaces::root(&root)? {
            if (options.command == "run"
                || options.command == "uninstall"
                || (options.command == "install" && !options.arguments.is_empty())
                || (options.command == "update" && options.latest))
                && options.workspace.is_empty()
                && !options.workspaces
            {
                options.workspace.push(
                    root.strip_prefix(&workspace_root)?
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            root = workspace_root;
        }
        if options.workspaces || !options.workspace.is_empty() {
            let data = crate::manifest::read(&root)?.context("workspaces require package.json")?;
            let workspaces = crate::workspaces::discover(&root, &data)?;
            let selected = crate::workspaces::selected(&workspaces, &options.workspace)?;
            anyhow::ensure!(!selected.is_empty(), "no workspaces found");
            if options.command == "run" {
                let config = config::Config::load(&root, &options)?;
                return commands::workspace_run::run(&root, &selected, &options, &config);
            }
            // Install is a single shared graph. Manifest mutation is scoped separately.
            anyhow::ensure!(
                matches!(
                    options.command.as_str(),
                    "install" | "ci" | "update" | "uninstall"
                ),
                "workspace selection supports run, install, ci, update and uninstall"
            );
        }
    }
    let config = config::Config::load(&root, &options)?;
    profile.mark("root_config_ms");
    if matches!(
        options.command.as_str(),
        "login" | "adduser" | "logout" | "whoami" | "pack" | "publish" | "dist-tag"
    ) {
        anyhow::ensure!(
            !options.workspaces && options.workspace.is_empty(),
            "authentication and publication commands do not support workspace selection; use --prefix PATH"
        );
        return tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(async {
                if matches!(
                    options.command.as_str(),
                    "login" | "adduser" | "logout" | "whoami"
                ) {
                    commands::auth::run(&options, &config).await
                } else {
                    commands::publish::run(&root, &options, &config).await
                }
            });
    }
    match options.command.as_str() {
        "ls" => commands::packages::list(&root, &options),
        "fund" => commands::packages::fund(&root, &options),
        "explain" => commands::explain::run(&root, &options),
        "version" => {
            commands::version::run(&root, &options, &config)?;
            if npm_invocation && options.arguments.is_empty() {
                cli::print_npm_compatibility_note();
            }
            Ok(())
        }
        "get" => config.print(&options.arguments, options.json),
        "run" => commands::run::run(&root, &options, &config),
        "init" => commands::init::run(&root, &options),
        "view" | "install" | "uninstall" | "ci" | "exec" | "create" | "outdated" | "update"
        | "prune" | "rebuild" | "audit" => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            profile.mark("runtime_setup_ms");
            let result = runtime.block_on(async {
                if options.command == "view" {
                    commands::view::run(&root, &options, &config).await
                } else {
                    install::run(&root, &options, &config).await
                }
            });
            profile.mark("command_ms");
            drop(runtime);
            profile.mark("runtime_drop_ms");
            result
        }
        _ => bail!("unsupported command: {}", options.command),
    }
}

fn arguments() -> Result<(bool, Vec<String>)> {
    let mut args = std::env::args_os();
    let npm_name = args.next().is_some_and(|name| {
        Path::new(&name).file_name().is_some_and(|name| {
            ["npm", "npm.exe", "npm.cmd", "npm.ps1"].iter().any(|npm| {
                if cfg!(windows) {
                    name.eq_ignore_ascii_case(npm)
                } else {
                    name == *npm
                }
            })
        })
    });
    let mut args = args.peekable();
    let npm_alias = args.next_if(|arg| arg == NPM_ALIAS_FLAG).is_some();
    let args = args
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| anyhow::anyhow!("command line contains a non-UTF-8 argument"))
        })
        .collect::<Result<_>>()?;
    Ok((npm_name || npm_alias, args))
}
