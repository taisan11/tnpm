mod app;
mod cli;
mod commands;
mod config;
mod engine;
mod fs;
mod global;
mod http;
mod install;
mod json;
mod jsr;
mod lockfile;
mod manifest;
mod profile;
mod registry;
mod runner;
mod scripts;
mod semver;
mod spec;
mod time;
mod toolchain;
mod util;
mod workspaces;

use util::style::{self, progress};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> std::process::ExitCode {
    let mut profile = profile::Profile::new("process");
    profile.timestamp("entered_unix");
    if let Some(result) = runner::internal() {
        return match result {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error:#}");
                if let Some(error) = error.downcast_ref::<scripts::CommandFailed>() {
                    std::process::ExitCode::from(error.0.code().unwrap_or(1).clamp(1, 255) as u8)
                } else {
                    std::process::ExitCode::FAILURE
                }
            }
        };
    }
    let parsed = arguments().and_then(cli::parse);
    style::init();
    if let Some(color) = parsed
        .as_ref()
        .ok()
        .and_then(|options| options.as_ref())
        .and_then(|options| options.color)
    {
        style::configure(Some(color));
    }
    let suppress_footer = parsed
        .as_ref()
        .ok()
        .and_then(|options| options.as_ref())
        .and_then(|options| {
            options
                .loglevel
                .clone()
                .or_else(|| std::env::var("npm_config_loglevel").ok())
        })
        .is_some_and(|level| matches!(level.as_str(), "silent" | "error" | "warn"));
    profile.mark("initialize_ms");
    let result = match parsed {
        Ok(Some(options)) => app::run(options),
        Ok(None) => Ok(()),
        Err(error) => Err(error),
    };
    profile.mark("application_ms");
    progress::finish();
    let status = match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "{}",
                style::stderr(&format!("tnpm: {error}"), style::Tone::Error)
            );
            for cause in error.chain().skip(1) {
                eprintln!(
                    "{}",
                    style::stderr(&format!("  caused by: {cause}"), style::Tone::Muted)
                );
            }
            if let Some(error) = error.downcast_ref::<scripts::CommandFailed>() {
                std::process::ExitCode::from(error.0.code().unwrap_or(1).clamp(1, 255) as u8)
            } else {
                std::process::ExitCode::FAILURE
            }
        }
    };
    // Flush machine-readable/normal output before the final diagnostic footer.
    use std::io::Write;
    let _ = std::io::stdout().flush();
    if !suppress_footer && std::env::var_os(scripts::LIFECYCLE_ENV).is_none() {
        eprintln!(
            "{}",
            style::stderr(
                &format!(
                    "tnpm v{}({})",
                    env!("CARGO_PKG_VERSION"),
                    env!("TNPM_BUILD_COMMIT")
                ),
                style::Tone::Muted
            )
        );
    }
    profile.mark("output_ms");
    profile.timestamp("leaving_unix");
    status
}

fn arguments() -> anyhow::Result<Vec<String>> {
    std::env::args_os()
        .skip(1)
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| anyhow::anyhow!("command line contains a non-UTF-8 argument"))
        })
        .collect()
}
