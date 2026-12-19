//! Atomic file replacement and process-local temporary-file identifiers.
use crate::json::Value;
use anyhow::{Context, Result};
use std::{fs, io, io::Write, path::Path};

pub fn write_json(path: &Path, value: &Value) -> Result<()> {
    write_text(path, &format!("{}\n", value.pretty()))
}

pub fn write_text(path: &Path, text: &str) -> Result<()> {
    write_atomic(path, text.as_bytes(), false)
        .with_context(|| format!("could not write {}", path.display()))
}

pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic(path, bytes, true)
}

fn write_atomic(path: &Path, bytes: &[u8], private: bool) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)?;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    } else {
        fs::create_dir_all(parent)?;
    }
    #[cfg(not(unix))]
    fs::create_dir_all(parent)?;
    // A crashed process can leave a temporary file whose name a recycled PID
    // would reuse. Keep advancing the suffix instead of failing the write.
    let (temp, mut file) = loop {
        let candidate = parent.join(format!(
            ".tnpm-{}-{}{}",
            std::process::id(),
            unique(),
            if private { ".tmp" } else { "" }
        ));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if private {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&candidate) {
            Ok(file) => break (candidate, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = (|| {
        file.write_all(bytes)?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

pub fn unique() -> u64 {
    static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
