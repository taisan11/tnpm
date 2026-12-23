//! Installed-tree fingerprints and shared-store integrity verification.
use super::{context::Context, flag};
use crate::{json::Value, lockfile::Lockfile};
use anyhow::{Context as _, Result, bail};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

fn hash_file(path: &Path, hash: &mut Sha256) -> Result<()> {
    let mut file = fs::File::open(path)?;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(())
}

fn visit(directory: &Path, relative: &Path, hash: &mut Sha256, depth: usize) -> Result<()> {
    if depth > 128 {
        bail!("package directory nesting exceeds 128 levels");
    }
    let mut entries =
        fs::read_dir(directory.join(relative))?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        if name == "node_modules" {
            continue;
        }
        let path = relative.join(&name);
        let metadata = fs::symlink_metadata(entry.path())?;
        let display = path.to_string_lossy().replace('\\', "/");
        if metadata.file_type().is_symlink() {
            bail!("package contains an unexpected symlink: {display}");
        }
        hash.update((display.len() as u64).to_le_bytes());
        hash.update(display.as_bytes());
        if metadata.is_dir() {
            hash.update([1u8]);
            visit(directory, &path, hash, depth + 1)?;
        } else if metadata.is_file() {
            hash.update([2u8]);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                hash.update([u8::from(metadata.permissions().mode() & 0o111 != 0)]);
            }
            hash_file(&entry.path(), hash)?;
        } else {
            bail!("package contains a special file: {display}");
        }
    }
    Ok(())
}

pub(super) fn package_fingerprint(directory: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    visit(directory, Path::new(""), &mut hash, 0)?;
    Ok(const_hex::encode(hash.finalize()))
}

pub(super) fn fingerprints(
    root: &Path,
    lock: &Lockfile,
    selected: &std::collections::BTreeSet<String>,
) -> Result<BTreeMap<String, Value>> {
    let isolated = super::isolated::active(root);
    let mut files = BTreeMap::new();
    for path in selected {
        let entry = &lock.packages[path];
        if flag(entry, "link") {
            continue;
        }
        let directory = if isolated {
            super::isolated::package_path(root, path)
        } else {
            root.join(path)
        };
        if !directory.is_dir() {
            continue;
        }
        let fingerprint = package_fingerprint(&directory)
            .with_context(|| format!("could not fingerprint {path}"))?;
        files.insert(path.clone(), Value::from(fingerprint.as_str()));
    }
    Ok(files)
}

fn read_hidden(root: &Path) -> Result<(BTreeMap<String, Value>, BTreeMap<String, Value>)> {
    let path = root.join("node_modules/.tnpm-lock.json");
    let text = fs::read_to_string(&path)
        .with_context(|| format!("{} is missing; run install first", path.display()))?;
    let value = Value::parse(&text).context("invalid hidden lockfile")?;
    let packages = value
        .get("packages")
        .and_then(|value| match value {
            Value::Object(entries) => Some(entries.clone().into_iter().collect()),
            _ => None,
        })
        .context("hidden lockfile has no packages object")?;
    let files = value
        .get("tnpmFiles")
        .and_then(|value| match value {
            Value::Object(entries) => Some(entries.clone().into_iter().collect()),
            _ => None,
        })
        .unwrap_or_default();
    Ok((packages, files))
}

fn object_name(name: &str) -> Option<&str> {
    let digest = name.strip_suffix("-x").unwrap_or(name);
    (digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit())).then_some(digest)
}

fn check_store(store: &Path, errors: &mut Vec<String>) -> Result<(usize, usize)> {
    let mut checked = 0usize;
    let mut corrupt = 0usize;
    let files = store.join("files-v1");
    if files.is_dir() {
        let mut stack = vec![files];
        while let Some(directory) = stack.pop() {
            for entry in fs::read_dir(&directory)? {
                let entry = entry?;
                let path = entry.path();
                let metadata = fs::symlink_metadata(&path)?;
                if metadata.file_type().is_symlink() {
                    corrupt += 1;
                    errors.push(format!("store contains a symlink: {}", path.display()));
                    continue;
                }
                if metadata.is_dir() {
                    stack.push(path);
                    continue;
                }
                if !metadata.is_file() {
                    corrupt += 1;
                    errors.push(format!("store contains a special file: {}", path.display()));
                    continue;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                let Some(expected) = object_name(&name) else {
                    corrupt += 1;
                    errors.push(format!("store object has an invalid name: {name}"));
                    continue;
                };
                checked += 1;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if metadata.permissions().mode() & 0o222 != 0 {
                        corrupt += 1;
                        errors.push(format!("store object is writable: {name}"));
                    }
                }
                let mut hash = Sha256::new();
                hash_file(&path, &mut hash)?;
                let actual = const_hex::encode(hash.finalize());
                if actual != expected {
                    corrupt += 1;
                    errors.push(format!(
                        "store object checksum mismatch: {name} (expected {expected}, got {actual})"
                    ));
                }
            }
        }
    }
    let indexes = store.join("files-index-v1");
    if indexes.is_dir() {
        for entry in fs::read_dir(&indexes)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => {
                    corrupt += 1;
                    errors.push(format!("could not read index {}: {error}", path.display()));
                    continue;
                }
            };
            let index = match Value::parse(&text) {
                Ok(index) => index,
                Err(error) => {
                    corrupt += 1;
                    errors.push(format!("invalid index {}: {error}", path.display()));
                    continue;
                }
            };
            let Some(files) = index.get("files") else {
                continue;
            };
            for (_, record) in files.members() {
                let Some(object) = record.str("object") else {
                    corrupt += 1;
                    errors.push(format!("index record has no object: {}", path.display()));
                    continue;
                };
                let Some(digest) = object_name(object) else {
                    corrupt += 1;
                    errors.push(format!("index references an invalid object: {object}"));
                    continue;
                };
                let object_path = store.join("files-v1").join(&digest[..2]).join(object);
                if !object_path.is_file() {
                    corrupt += 1;
                    errors.push(format!("index references a missing object: {object}"));
                }
            }
        }
    }
    Ok((checked, corrupt))
}

pub(super) fn run(ctx: &Context<'_>, root: &Path) -> Result<()> {
    let lock =
        Lockfile::read(root)?.context("verify requires tnpm-lock.json; run install first")?;
    let (hidden, recorded) = read_hidden(root)?;
    let isolated = super::isolated::active(root);
    let mut errors = Vec::new();
    let mut checked = 0usize;
    let mut mismatched = 0usize;
    for (path, entry) in &hidden {
        if path.is_empty() || flag(entry, "link") {
            continue;
        }
        if !lock.packages.contains_key(path) {
            errors.push(format!("installed package is not in the lockfile: {path}"));
            mismatched += 1;
            continue;
        }
        checked += 1;
        let directory = if isolated {
            super::isolated::package_path(root, path)
        } else {
            root.join(path)
        };
        if !directory.is_dir() {
            errors.push(format!("installed package is missing: {path}"));
            mismatched += 1;
            continue;
        }
        let actual = match package_fingerprint(&directory) {
            Ok(value) => value,
            Err(error) => {
                errors.push(format!("{path}: {error:#}"));
                mismatched += 1;
                continue;
            }
        };
        match recorded.get(path).and_then(Value::string) {
            Some(expected) if expected == actual => {}
            Some(expected) => {
                errors.push(format!(
                    "installed files changed since install: {path} (expected {expected}, got {actual})"
                ));
                mismatched += 1;
            }
            None => {
                errors.push(format!(
                    "no recorded file fingerprint for {path}; run install"
                ));
                mismatched += 1;
            }
        }
    }
    let store_dir = PathBuf::from(ctx.config.get("store-dir").context("missing store-dir")?);
    let (objects, corrupt) = check_store(&store_dir, &mut errors)?;
    if ctx.options.json {
        let mut report = Value::object();
        report.set("ok", Value::Bool(errors.is_empty()));
        let mut packages = Value::object();
        packages.set("checked", Value::Number(checked.to_string()));
        packages.set("mismatched", Value::Number(mismatched.to_string()));
        report.set("packages", packages);
        let mut store = Value::object();
        store.set("objects", Value::Number(objects.to_string()));
        store.set("corrupt", Value::Number(corrupt.to_string()));
        report.set("store", store);
        report.set(
            "errors",
            Value::Array(errors.iter().map(|e| Value::from(e.as_str())).collect()),
        );
        println!("{}", report.pretty());
    } else {
        for error in &errors {
            eprintln!("tnpm: verify: {error}");
        }
        if errors.is_empty() {
            println!("verified {checked} packages and {objects} store objects");
        }
    }
    if !errors.is_empty() {
        bail!("verification failed with {} error(s)", errors.len());
    }
    Ok(())
}
