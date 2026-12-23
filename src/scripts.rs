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
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn command_output(
    root: &Path,
    manifest: &Value,
    event: &str,
    (text, args): (&str, &[String]),
    extra: Option<&Path>,
    engine: Engine,
    mode: OutputMode,
    sandbox: bool,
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
    let sandbox_temp = if sandbox {
        let temp = tempfile::Builder::new()
            .prefix("tnpm-sandbox-")
            .tempdir()
            .context("could not create build sandbox directory")?;
        Some(temp)
    } else {
        None
    };
    #[cfg(not(windows))]
    let mut child = {
        #[cfg(target_os = "macos")]
        let c = if let Some(temp) = &sandbox_temp {
            let profile = macos_profile(root, temp.path());
            let mut c = Command::new("/usr/bin/sandbox-exec");
            c.arg("-p")
                .arg(profile)
                .arg("--")
                .arg("sh")
                .arg("-c")
                .arg(&text);
            c
        } else {
            let mut c = Command::new("sh");
            c.arg("-c").arg(text);
            c
        };
        #[cfg(not(target_os = "macos"))]
        let mut c = {
            let mut c = Command::new("sh");
            c.arg("-c").arg(&text);
            if let Some(temp) = &sandbox_temp {
                linux_sandbox(&mut c, root, temp.path())?;
            }
            c
        };
        c
    };
    #[cfg(windows)]
    let mut child = {
        let mut c = Command::new("cmd");
        c.arg("/d").arg("/s").arg("/c").arg(text);
        c
    };
    if let Some(temp) = &sandbox_temp {
        let tmp = temp.path().join("tmp");
        std::fs::create_dir_all(&tmp)?;
        child.env("TMPDIR", &tmp).env("TMP", &tmp).env("TEMP", &tmp);
        scrub_sandbox_env(&mut child);
    }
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

#[cfg(target_os = "macos")]
fn seatbelt_escape(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

#[cfg(target_os = "macos")]
fn macos_profile(package: &Path, temp: &Path) -> String {
    format!(
        "(version 1)\n(allow default)\n(deny network*)\n(deny file-write*)\n(allow file-write* (literal \"/dev/null\") (literal \"/dev/tty\") (subpath \"{}\") (subpath \"{}\"))\n",
        seatbelt_escape(package),
        seatbelt_escape(temp),
    )
}

fn scrub_sandbox_env(child: &mut Command) {
    let remove: Vec<_> = env::vars_os()
        .filter_map(|(key, _)| {
            let key = key.into_string().ok()?;
            let upper = key.to_ascii_uppercase();
            (matches!(
                upper.as_str(),
                "SSH_AUTH_SOCK" | "GIT_ASKPASS" | "SSH_ASKPASS"
            ) || upper.starts_with("AWS_")
                || upper.contains("TOKEN")
                || upper.contains("SECRET")
                || upper.contains("PASSWORD")
                || upper.contains("API_KEY"))
            .then_some(key)
        })
        .collect();
    for key in remove {
        child.env_remove(key);
    }
}

#[cfg(target_os = "linux")]
fn linux_sandbox(child: &mut Command, package: &Path, temp: &Path) -> Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::process::CommandExt;

    let package = CString::new(package.as_os_str().as_bytes())
        .map_err(|_| anyhow::anyhow!("build sandbox path contains NUL"))?;
    let temp = CString::new(temp.as_os_str().as_bytes())
        .map_err(|_| anyhow::anyhow!("build sandbox path contains NUL"))?;
    // SAFETY: the pre_exec closure only performs async-signal-safe syscalls
    // using paths prepared before fork.
    unsafe {
        child.pre_exec(move || linux_apply_sandbox(&package, &temp));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn linux_apply_sandbox(package: &std::ffi::CStr, temp: &std::ffi::CStr) -> std::io::Result<()> {
    use std::os::fd::{AsRawFd, FromRawFd};
    const SYS_LANDLOCK_CREATE_RULESET: libc::c_long = 444;
    const SYS_LANDLOCK_ADD_RULE: libc::c_long = 445;
    const SYS_LANDLOCK_RESTRICT_SELF: libc::c_long = 446;
    const LANDLOCK_CREATE_RULESET_VERSION: u32 = 1 << 0;
    const LANDLOCK_RULE_PATH_BENEATH: u32 = 1;
    const EXECUTE: u64 = 1 << 0;
    const WRITE_FILE: u64 = 1 << 1;
    const READ_FILE: u64 = 1 << 2;
    const READ_DIR: u64 = 1 << 3;
    const REMOVE_DIR: u64 = 1 << 4;
    const REMOVE_FILE: u64 = 1 << 5;
    const MAKE_CHAR: u64 = 1 << 6;
    const MAKE_DIR: u64 = 1 << 7;
    const MAKE_REG: u64 = 1 << 8;
    const MAKE_SOCK: u64 = 1 << 9;
    const MAKE_FIFO: u64 = 1 << 10;
    const MAKE_BLOCK: u64 = 1 << 11;
    const MAKE_SYM: u64 = 1 << 12;
    const REFER: u64 = 1 << 13;
    const TRUNCATE: u64 = 1 << 14;
    #[repr(C)]
    struct RulesetAttr {
        handled_access_fs: u64,
    }
    #[repr(C)]
    struct PathBeneathAttr {
        allowed_access: u64,
        parent_fd: i32,
    }
    let abi = unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            std::ptr::null::<RulesetAttr>(),
            0usize,
            LANDLOCK_CREATE_RULESET_VERSION,
        )
    };
    if abi < 1 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "build sandbox requires Landlock support",
        ));
    }
    let mut handled = EXECUTE
        | WRITE_FILE
        | READ_FILE
        | READ_DIR
        | REMOVE_DIR
        | REMOVE_FILE
        | MAKE_CHAR
        | MAKE_DIR
        | MAKE_REG
        | MAKE_SOCK
        | MAKE_FIFO
        | MAKE_BLOCK
        | MAKE_SYM;
    if abi >= 2 {
        handled |= REFER;
    }
    if abi >= 3 {
        handled |= TRUNCATE;
    }
    let attr = RulesetAttr {
        handled_access_fs: handled,
    };
    let ruleset = unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            &attr as *const RulesetAttr,
            std::mem::size_of::<RulesetAttr>(),
            0u32,
        )
    };
    if ruleset < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let ruleset = unsafe { std::os::fd::OwnedFd::from_raw_fd(ruleset as i32) };
    let read_only = READ_FILE | READ_DIR | EXECUTE;
    let add = |path: &std::ffi::CStr, access: u64| -> std::io::Result<()> {
        let file = unsafe { libc::open(path.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if file < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let file = unsafe { std::os::fd::OwnedFd::from_raw_fd(file) };
        let rule = PathBeneathAttr {
            allowed_access: access & handled,
            parent_fd: file.as_raw_fd(),
        };
        let result = unsafe {
            libc::syscall(
                SYS_LANDLOCK_ADD_RULE,
                ruleset.as_raw_fd(),
                LANDLOCK_RULE_PATH_BENEATH,
                &rule as *const PathBeneathAttr,
                0u32,
            )
        };
        if result < 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    };
    add(
        std::ffi::CStr::from_bytes_with_nul(b"/\0").unwrap(),
        read_only,
    )?;
    let all = handled;
    add(package, all)?;
    add(temp, all)?;
    let no_new_privs = unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) };
    if no_new_privs != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let result = unsafe { libc::syscall(SYS_LANDLOCK_RESTRICT_SELF, ruleset.as_raw_fd(), 0u32) };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // Block IPv4/IPv6 sockets; Unix sockets remain available for local tooling.
    #[repr(C)]
    struct SockFilter {
        code: u16,
        jt: u8,
        jf: u8,
        k: u32,
    }
    #[repr(C)]
    struct SockFprog {
        len: u16,
        filter: *const SockFilter,
    }
    const BPF_LD_W_ABS: u16 = 0x20;
    const BPF_JMP_JEQ_K: u16 = 0x15;
    const BPF_RET_K: u16 = 0x06;
    const SECCOMP_RET_ALLOW: u32 = 0x7fff_0000;
    const SECCOMP_RET_ERRNO: u32 = 0x0005_0000;
    let filters = [
        SockFilter {
            code: BPF_LD_W_ABS,
            jt: 0,
            jf: 0,
            k: 0,
        },
        SockFilter {
            code: BPF_JMP_JEQ_K,
            jt: 0,
            jf: 4,
            k: libc::SYS_socket as u32,
        },
        SockFilter {
            code: BPF_LD_W_ABS,
            jt: 0,
            jf: 0,
            k: 16,
        },
        SockFilter {
            code: BPF_JMP_JEQ_K,
            jt: 1,
            jf: 0,
            k: libc::AF_INET as u32,
        },
        SockFilter {
            code: BPF_JMP_JEQ_K,
            jt: 0,
            jf: 1,
            k: libc::AF_INET6 as u32,
        },
        SockFilter {
            code: BPF_RET_K,
            jt: 0,
            jf: 0,
            k: SECCOMP_RET_ERRNO | libc::EPERM as u32,
        },
        SockFilter {
            code: BPF_RET_K,
            jt: 0,
            jf: 0,
            k: SECCOMP_RET_ALLOW,
        },
    ];
    let program = SockFprog {
        len: filters.len() as u16,
        filter: filters.as_ptr(),
    };
    let result = unsafe {
        libc::prctl(
            libc::PR_SET_SECCOMP,
            2, // SECCOMP_MODE_FILTER
            &program as *const SockFprog,
            0,
            0,
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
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
    lifecycle(
        root,
        manifest,
        event,
        extra,
        OutputMode::Inherit,
        engine,
        false,
    )
}

fn lifecycle(
    root: &Path,
    manifest: &Value,
    event: &str,
    extra: Option<&Path>,
    mode: OutputMode,
    engine: Engine,
    sandbox: bool,
) -> Result<()> {
    if let Some(text) = manifest.get("scripts").and_then(|s| s.str(event)) {
        command_output(
            root,
            manifest,
            event,
            (text, &[]),
            extra,
            engine,
            mode,
            sandbox,
        )?;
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

pub fn native_build_with_sandbox(
    root: &Path,
    manifest: &Value,
    mode: OutputMode,
    engine: Engine,
    sandbox: bool,
) -> Result<()> {
    let command = if let Some(path) = std::env::var_os("npm_config_node_gyp") {
        format!("node {} rebuild", quote(&path.to_string_lossy()))
    } else {
        "node-gyp rebuild".to_owned()
    };
    command_output(
        root,
        manifest,
        "install",
        (&command, &[]),
        None,
        engine,
        mode,
        sandbox,
    )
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
    lifecycle(root, manifest, event, None, mode, engine, false)
}

pub fn lifecycle_with_sandbox(
    root: &Path,
    manifest: &Value,
    event: &str,
    mode: OutputMode,
    engine: Engine,
    sandbox: bool,
) -> Result<()> {
    lifecycle(root, manifest, event, None, mode, engine, sandbox)
}

pub fn dependency_lifecycle_with_mode(
    root: &Path,
    manifest: &Value,
    event: &str,
    mode: OutputMode,
    engine: Engine,
    sandbox: bool,
) -> Result<()> {
    lifecycle(root, manifest, event, None, mode, engine, sandbox)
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
