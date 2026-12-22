//! Runtime compatibility checks shared by roots and installed packages.
use super::context::Context;
use crate::{engine::Engine, json::Value, semver};
use anyhow::{Result, bail};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn accepts(data: Option<&Value>, current: &str) -> bool {
    let values = match data {
        Some(Value::String(s)) => vec![s.as_str()],
        Some(Value::Array(values)) => values.iter().filter_map(Value::string).collect(),
        _ => return true,
    };
    !values.iter().any(|v| *v == format!("!{current}"))
        && (!values.iter().any(|v| !v.starts_with('!'))
            || values.contains(&current)
            || values.contains(&"any"))
}

pub(super) fn compatible(data: &Value) -> bool {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let cpu = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        other => other,
    };
    let libc = if cfg!(target_env = "musl") {
        "musl"
    } else {
        "glibc"
    };
    accepts(data.get("os"), os)
        && accepts(data.get("cpu"), cpu)
        && (os != "linux" || accepts(data.get("libc"), libc))
}

pub(super) fn engines(ctx: &Context<'_>, data: &Value, label: &str) -> Result<()> {
    let Some(engines) = data.get("engines") else {
        return Ok(());
    };
    let strict = ctx.options.engine_strict || ctx.config.enabled("engine-strict");
    let force = ctx.options.force || ctx.config.enabled("force");
    for (engine, required) in engines.members() {
        let Some(required) = required.string() else {
            continue;
        };
        let actual = match engine.as_str() {
            "node" => ctx.node_version(),
            "bun" if ctx.engine == Engine::Bun => ctx.bun_version(),
            "tnpm" => Some(env!("CARGO_PKG_VERSION").to_owned()),
            _ => continue,
        };
        if actual
            .as_deref()
            .is_some_and(|v| semver::satisfies(v, required) == Some(true))
        {
            continue;
        }
        let message = format!(
            "EBADENGINE: {label} requires {engine}@{required}, current {}",
            actual.as_deref().unwrap_or("unavailable")
        );
        if strict && !force {
            bail!("{message}");
        }
        crate::util::style::progress::message(format_args!("tnpm: warning: {message}"));
    }
    Ok(())
}

pub(super) fn node_version(engine: Engine, cache: Option<&Path>) -> Option<String> {
    match engine {
        Engine::Node => {
            let executable = find_node()?;
            query_version("node", &executable, &["--version"], cache)
        }
        Engine::Bun => {
            let executable = Engine::bun_path().ok()?;
            query_version(
                "bun-node",
                &executable,
                &["--no-install", "-p", "process.versions.node"],
                cache,
            )
        }
    }
}

pub(super) fn bun_version(cache: Option<&Path>) -> Option<String> {
    let executable = Engine::bun_path().ok()?;
    query_version("bun", &executable, &["--version"], cache)
}

fn find_node() -> Option<PathBuf> {
    let name = if cfg!(windows) { "node.exe" } else { "node" };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|path| path.join(name))
        .find(|path| {
            let Ok(metadata) = path.metadata() else {
                return false;
            };
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if metadata.permissions().mode() & 0o111 == 0 {
                    return false;
                }
            }
            metadata.is_file()
        })
        .and_then(|path| path.canonicalize().ok())
}

fn tool_fingerprint(path: &Path) -> Option<(String, String, String)> {
    let metadata = std::fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some((
        path.to_str()?.to_owned(),
        metadata.len().to_string(),
        modified.to_string(),
    ))
}

fn query_version(
    key: &str,
    executable: &Path,
    args: &[&str],
    cache: Option<&Path>,
) -> Option<String> {
    let fingerprint = tool_fingerprint(executable);
    if let (Some((path, length, modified)), Some(cache)) = (&fingerprint, cache) {
        let file = cache.join(format!("{key}.json"));
        if let Ok(text) = std::fs::read_to_string(file)
            && let Ok(value) = crate::json::Value::parse(&text)
            && value.str("path") == Some(path.as_str())
            && value.str("length") == Some(length.as_str())
            && value.str("modified") == Some(modified.as_str())
            && let Some(version) = value.str("version")
        {
            return Some(version.to_owned());
        }
    }
    let output = Command::new(executable).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8_lossy(&output.stdout)
        .trim()
        .trim_start_matches('v')
        .to_owned();
    if let (Some((path, length, modified)), Some(cache)) = (fingerprint, cache)
        && std::fs::create_dir_all(cache).is_ok()
    {
        let mut value = crate::json::Value::object();
        value.set("path", crate::json::Value::from(path.as_str()));
        value.set("length", crate::json::Value::from(length.as_str()));
        value.set("modified", crate::json::Value::from(modified.as_str()));
        value.set("version", crate::json::Value::from(version.as_str()));
        let _ = std::fs::write(
            cache.join(format!("{key}.json")),
            format!("{}\n", value.pretty()),
        );
    }
    Some(version)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn platform_values_accept_strings_arrays_and_negations() {
        assert!(accepts(Some(&Value::from("linux")), "linux"));
        assert!(!accepts(Some(&Value::from("!linux")), "linux"));
        assert!(!accepts(
            Some(&Value::parse(r#"["glibc","!musl"]"#).unwrap()),
            "musl"
        ));
        assert!(accepts(
            Some(&Value::parse(r#"["!musl"]"#).unwrap()),
            "glibc"
        ));
    }
}
