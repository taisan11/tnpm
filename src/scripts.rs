//! Shared process execution, lifecycle hooks, and local binary discovery.
use crate::{engine::Engine, json::Value};
use anyhow::{Context, Result};
use std::{
    env,
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    sync::Mutex,
};

#[derive(Debug)]
pub struct CommandFailed(pub ExitStatus);
impl std::fmt::Display for CommandFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "command exited with {}", self.0)
    }
}
impl std::error::Error for CommandFailed {}

pub fn check(status: ExitStatus) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        Err(CommandFailed(status).into())
    }
}

#[derive(Clone, Copy)]
pub enum OutputMode {
    Inherit,
    StdoutToStderr,
    QuietOnSuccess,
}

const MAX_CAPTURED_OUTPUT: usize = 1024 * 1024;
/// Marker set for lifecycle child processes so nested tnpm invocations skip the version footer.
pub const LIFECYCLE_ENV: &str = "TNPM_LIFECYCLE";

pub fn command(
    root: &Path,
    manifest: &Value,
    event: &str,
    text: &str,
    args: &[String],
    extra: Option<&Path>,
    engine: Engine,
) -> Result<()> {
    command_output(
        root,
        manifest,
        event,
        (text, args),
        extra,
        engine,
        OutputMode::Inherit,
    )
}

fn command_output(
    root: &Path,
    manifest: &Value,
    event: &str,
    (text, args): (&str, &[String]),
    extra: Option<&Path>,
    engine: Engine,
    mode: OutputMode,
) -> Result<()> {
    let shim = engine.shim()?;
    let paths = script_paths(root, shim.as_ref(), extra);
    let script = text;
    let text = if args.is_empty() {
        text.to_owned()
    } else {
        format!(
            "{text} {}",
            args.iter().map(|s| quote(s)).collect::<Vec<_>>().join(" ")
        )
    };
    #[cfg(not(windows))]
    let mut child = {
        let mut c = Command::new("sh");
        c.arg("-c").arg(text);
        c
    };
    #[cfg(windows)]
    let mut child = {
        let mut c = Command::new("cmd");
        c.arg("/d").arg("/s").arg("/c").arg(text);
        c
    };
    let mut path = std::ffi::OsString::new();
    for (index, entry) in paths.iter().enumerate() {
        if index > 0 {
            path.push(if cfg!(windows) { ";" } else { ":" });
        }
        path.push(entry);
    }
    child
        .current_dir(root)
        .env("PATH", path)
        .env("npm_lifecycle_event", event)
        .env("npm_lifecycle_script", script)
        .env("npm_package_json", root.join("package.json"))
        .env("npm_package_name", manifest.str("name").unwrap_or(""))
        .env("npm_package_version", manifest.str("version").unwrap_or(""))
        .env("npm_execpath", env::current_exe()?)
        .env(LIFECYCLE_ENV, "1")
        .env("INIT_CWD", env::current_dir()?);
    if matches!(mode, OutputMode::StdoutToStderr) {
        child.stdout(std::process::Stdio::from(std::io::stderr()));
    }
    let status = match mode {
        OutputMode::QuietOnSuccess => captured_status(&mut child),
        OutputMode::Inherit | OutputMode::StdoutToStderr => {
            let stdout_to_stderr = matches!(mode, OutputMode::StdoutToStderr);
            // On a real terminal, hand stdio to the child so `isatty` works, matching
            // npm. Keep forwarding when output is redirected (JSON, CI, pipes).
            let inherit =
                !stdout_to_stderr && io::stdout().is_terminal() && io::stderr().is_terminal();
            if crate::util::style::progress::active() && !inherit {
                streaming_status(&mut child, stdout_to_stderr)
            } else {
                crate::util::style::progress::finish();
                child.status().map_err(Into::into)
            }
        }
    }
    .with_context(|| format!("could not run {event} script"))?;
    check(status).with_context(|| format!("{event} script failed"))
}

pub fn script_paths(
    root: &Path,
    shim: Option<&tempfile::TempDir>,
    extra: Option<&Path>,
) -> Vec<PathBuf> {
    shim.iter()
        .map(|dir| dir.path().to_owned())
        .chain(extra.map(Path::to_owned))
        .chain(root.ancestors().map(|p| p.join("node_modules/.bin")))
        .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default()))
        .collect()
}

fn forward_output(
    mut input: impl Read,
    mut output: impl Write,
    line_open: &Mutex<bool>,
    terminal: bool,
) -> io::Result<()> {
    let mut buffer = [0; 8192];
    let mut failure = None;
    loop {
        let length = match input.read(&mut buffer) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if length == 0 {
            break;
        }
        // Keep draining after a write error. Returning early would leave the
        // child blocked on a full pipe and deadlock `child.wait()`.
        if failure.is_some() {
            continue;
        }
        let mut open = line_open.lock().unwrap_or_else(|e| e.into_inner());
        if terminal {
            crate::util::style::progress::finish();
        }
        if let Err(error) = output
            .write_all(&buffer[..length])
            .and_then(|()| output.flush())
        {
            failure = Some(error);
            continue;
        }
        if terminal {
            *open = buffer[length - 1] != b'\n';
        }
    }
    match failure {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn streaming_status(command: &mut Command, stdout_to_stderr: bool) -> Result<ExitStatus> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .context("script stdout pipe is missing")?;
    let stderr = child
        .stderr
        .take()
        .context("script stderr pipe is missing")?;
    let line_open = Mutex::new(false);
    let result = std::thread::scope(|scope| -> Result<ExitStatus> {
        let stdout = scope.spawn(|| {
            if stdout_to_stderr {
                forward_output(stdout, io::stderr(), &line_open, true)
            } else {
                forward_output(stdout, io::stdout(), &line_open, io::stdout().is_terminal())
            }
        });
        let stderr = scope.spawn(|| forward_output(stderr, io::stderr(), &line_open, true));
        let status = child.wait()?;
        stdout
            .join()
            .map_err(|_| anyhow::anyhow!("script stdout forwarding failed"))??;
        stderr
            .join()
            .map_err(|_| anyhow::anyhow!("script stderr forwarding failed"))??;
        Ok(status)
    });
    if *line_open.lock().unwrap_or_else(|e| e.into_inner()) {
        crate::util::style::progress::message(format_args!(""));
    }
    result
}

fn capture_output(mut input: impl Read, output: &Mutex<Vec<u8>>) -> io::Result<()> {
    let mut buffer = [0; 8192];
    loop {
        let length = match input.read(&mut buffer) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if length == 0 {
            break;
        }
        let mut captured = output.lock().unwrap_or_else(|e| e.into_inner());
        let remaining = MAX_CAPTURED_OUTPUT.saturating_sub(captured.len());
        if remaining > 0 {
            captured.extend_from_slice(&buffer[..length.min(remaining)]);
        }
    }
    Ok(())
}

fn captured_status(command: &mut Command) -> Result<ExitStatus> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .context("script stdout pipe is missing")?;
    let stderr = child
        .stderr
        .take()
        .context("script stderr pipe is missing")?;
    let captured = Mutex::new(Vec::new());
    let status = std::thread::scope(|scope| -> Result<ExitStatus> {
        let stdout = scope.spawn(|| capture_output(stdout, &captured));
        let stderr = scope.spawn(|| capture_output(stderr, &captured));
        let status = child.wait()?;
        stdout
            .join()
            .map_err(|_| anyhow::anyhow!("script stdout capture failed"))??;
        stderr
            .join()
            .map_err(|_| anyhow::anyhow!("script stderr capture failed"))??;
        Ok(status)
    })?;
    if !status.success() {
        let captured = captured.into_inner().unwrap_or_else(|e| e.into_inner());
        if !captured.is_empty() {
            crate::util::style::progress::finish();
            let mut stderr = io::stderr().lock();
            let _ = stderr.write_all(&captured);
            if !captured.ends_with(b"\n") {
                let _ = stderr.write_all(b"\n");
            }
            let _ = stderr.flush();
        }
    }
    Ok(status)
}

#[cfg(not(windows))]
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
#[cfg(windows)]
pub fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub fn lifecycle_with_bin(
    root: &Path,
    manifest: &Value,
    event: &str,
    extra: Option<&Path>,
    engine: Engine,
) -> Result<()> {
    lifecycle(root, manifest, event, extra, OutputMode::Inherit, engine)
}

fn lifecycle(
    root: &Path,
    manifest: &Value,
    event: &str,
    extra: Option<&Path>,
    mode: OutputMode,
    engine: Engine,
) -> Result<()> {
    if let Some(text) = manifest.get("scripts").and_then(|s| s.str(event)) {
        command_output(root, manifest, event, (text, &[]), extra, engine, mode)?;
    }
    Ok(())
}

pub fn implicit_native(root: &Path, manifest: &Value) -> bool {
    root.join("binding.gyp").is_file()
        && manifest.get("gypfile") != Some(&Value::Bool(false))
        && ["install", "preinstall"]
            .iter()
            .all(|s| manifest.get("scripts").and_then(|v| v.str(s)).is_none())
}

pub fn native_build(root: &Path, manifest: &Value, mode: OutputMode, engine: Engine) -> Result<()> {
    let command = if let Some(path) = std::env::var_os("npm_config_node_gyp") {
        format!("node {} rebuild", quote(&path.to_string_lossy()))
    } else {
        "node-gyp rebuild".to_owned()
    };
    command_output(root, manifest, "install", (&command, &[]), None, engine, mode)
        .context("native build failed; install node-gyp, Python, and a C/C++ toolchain or set npm_config_node_gyp")
}

pub fn lifecycle_output(
    root: &Path,
    manifest: &Value,
    event: &str,
    stdout_to_stderr: bool,
    engine: Engine,
) -> Result<()> {
    let mode = if stdout_to_stderr {
        OutputMode::StdoutToStderr
    } else {
        OutputMode::Inherit
    };
    lifecycle_with_mode(root, manifest, event, mode, engine)
}

pub fn lifecycle_with_mode(
    root: &Path,
    manifest: &Value,
    event: &str,
    mode: OutputMode,
    engine: Engine,
) -> Result<()> {
    lifecycle(root, manifest, event, None, mode, engine)
}

pub fn bins(manifest: &Value) -> Vec<(String, String)> {
    bins_value(manifest.get("bin"), manifest.str("name").unwrap_or(""))
}

pub fn bins_value(bin: Option<&Value>, name: &str) -> Vec<(String, String)> {
    match bin {
        Some(Value::String(path)) => {
            vec![(name.rsplit('/').next().unwrap_or("").into(), path.clone())]
        }
        Some(Value::Object(members)) => members
            .iter()
            .filter_map(|(name, value)| value.string().map(|s| (name.clone(), s.into())))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn local_bin(root: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains(['/', '\\']) || name == "." || name == ".." {
        return None;
    }
    root.ancestors().find_map(|ancestor| {
        let bin = ancestor.join("node_modules/.bin").join(name);
        if bin.is_file() {
            return Some(bin);
        }
        #[cfg(windows)]
        {
            let cmd = bin.with_file_name(format!("{name}.cmd"));
            if cmd.is_file() {
                return Some(cmd);
            }
        }
        None
    })
}
