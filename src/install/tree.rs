//! Installed-tree scanning, safe mutation, binary links, and lifecycle execution.
use super::{CONCURRENCY, context::Context, flag, store, summary};
use crate::{
    fs::unique,
    json::Value,
    lockfile::{self, Lockfile},
    manifest, scripts,
    util::style::progress::Phase,
};
use anyhow::{Context as _, Result, bail};
use futures_util::{StreamExt, stream};
use nojson::RawJson;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::{Path, PathBuf},
};

use store::{cache_extracted_package, cached_package, package_cache_path, tarball, unpack};

fn build_state(root: &Path) -> BTreeMap<String, Value> {
    let read = || {
        let text = fs::read_to_string(root.join("node_modules/.tnpm-lock.json")).ok()?;
        let raw = RawJson::parse(&text).ok()?;
        let builds = raw.value().to_member("tnpmBuilds").ok()?.optional()?;
        builds
            .to_object()
            .ok()?
            .map(|(path, value)| Some((path.try_into().ok()?, Value::from_raw(value).ok()?)))
            .collect::<Option<BTreeMap<_, _>>>()
    };
    read().unwrap_or_default()
}

fn build_fingerprint(ctx: &Context<'_>, entry: &Value, data: &Value, directory: &Path) -> Value {
    let mut value = lockfile::copy_fields(entry, &["name", "version", "resolved", "integrity"]);
    value.set(
        "scripts",
        data.get("scripts").cloned().unwrap_or(Value::Null),
    );
    value.set(
        "native",
        Value::Bool(scripts::implicit_native(directory, data)),
    );
    if ctx.engine == crate::engine::Engine::Bun {
        value.set("engine", Value::from("bun"));
    }
    value
}

fn retain_reachable(
    lock: &Lockfile,
    manifest: &Value,
    selected: &mut BTreeSet<String>,
) -> Result<()> {
    let used = lock.reachable_selected(manifest, selected)?;
    selected.retain(|p| used.contains(p));
    Ok(())
}

pub(super) fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

pub(super) fn ensure_safe_parents(root: &Path, relative: &str) -> Result<()> {
    let mut path = root.to_owned();
    for component in Path::new(relative).components() {
        path.push(component);
        if let Ok(meta) = fs::symlink_metadata(&path)
            && is_link(&meta)
        {
            bail!(
                "refusing to modify symlinked installation path: {}",
                path.display()
            );
        }
    }
    Ok(())
}

fn ensure_install_path(
    ctx: &Context<'_>,
    root: &Path,
    relative: &str,
    lock: &Lockfile,
) -> Result<()> {
    let mut current = root.to_owned();
    let mut logical = String::new();
    for component in Path::new(relative).components() {
        current.push(component);
        if !logical.is_empty() {
            logical.push('/');
        }
        logical.push_str(&component.as_os_str().to_string_lossy());
        if let Ok(meta) = fs::symlink_metadata(&current)
            && is_link(&meta)
        {
            let entry = lock
                .packages
                .get(&logical)
                .filter(|e| flag(e, "link"))
                .with_context(|| {
                    format!(
                        "refusing to modify symlinked installation path: {}",
                        current.display()
                    )
                })?;
            let target = super::sources::workspace_target(ctx, entry)?;
            if fs::canonicalize(&current)? != target {
                bail!(
                    "workspace link points to an unexpected target: {}",
                    current.display()
                );
            }
            current = target;
        }
    }
    Ok(())
}

pub(super) fn remove_path(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_link(&meta) => {
            #[cfg(windows)]
            if meta.is_dir() {
                // Junctions are directories with a reparse point. Remove the
                // link itself without traversing the target.
                fs::remove_dir(path)?;
            } else {
                fs::remove_file(path)?;
            }
            #[cfg(not(windows))]
            fs::remove_file(path)?;
        }
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path)?,
        Ok(_) => fs::remove_file(path)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn hidden_entries(root: &Path) -> Option<(Vec<(String, Value)>, std::time::SystemTime)> {
    let path = root.join("node_modules/.tnpm-lock.json");
    let modified = fs::metadata(&path).ok()?.modified().ok()?;
    let value = Value::parse(&fs::read_to_string(path).ok()?).ok()?;
    if value.get("tnpmLockfileVersion") != Some(&Value::Number("1".into())) {
        return None;
    }
    let Value::Object(fields) = value else {
        return None;
    };
    let (_, Value::Object(entries)) = fields.into_iter().find(|(k, _)| k == "packages")? else {
        return None;
    };
    Some((entries, modified))
}

fn hidden_lock(root: &Path) -> Option<(BTreeMap<String, Value>, std::time::SystemTime)> {
    let (entries, modified) = hidden_entries(root)?;
    let mut packages = BTreeMap::new();
    for (path, entry) in entries {
        if !lockfile::valid_location(&path)
            || !matches!(entry, Value::Object(_))
            || flag(&entry, "link")
        {
            return None;
        }
        let directory = root.join(&path);
        if fs::symlink_metadata(&directory)
            .ok()?
            .file_type()
            .is_symlink()
            || !directory.join("package.json").is_file()
            || fs::metadata(directory).ok()?.modified().ok()? >= modified
        {
            return None;
        }
        packages.insert(path, entry);
    }
    Some((packages, modified))
}

fn scan(ctx: &Context<'_>, root: &Path) -> Result<Lockfile> {
    let cached = hidden_lock(root);
    let result = scan_using(ctx, root, cached.as_ref().map(|(p, _)| p))?;
    // Any extra directory invalidates the *whole* hidden lock, not just that entry.
    if let Some((cached, _)) = cached
        && cached.keys().ne(result.packages.keys())
    {
        return scan_using(ctx, root, None);
    }
    Ok(result)
}

pub(super) fn snapshot(ctx: &Context<'_>, root: &Path) -> Result<Lockfile> {
    ensure_safe_parents(root, "node_modules")?;
    if super::isolated::active(root) {
        let mut lock = Lockfile::default();
        let entries = match hidden_entries(root) {
            Some((entries, _)) => entries,
            None => Lockfile::read(root)?
                .unwrap_or_default()
                .packages
                .into_iter()
                .collect(),
        };
        for (path, entry) in entries {
            if !lockfile::valid_location(&path) {
                continue;
            }
            let directory = if flag(&entry, "link") {
                root.join(&path)
            } else {
                super::isolated::package_path(root, &path)
            };
            if let Ok(Some(data)) = manifest::read(&directory) {
                lock.packages.insert(path, data);
            }
        }
        return Ok(lock);
    }
    scan(ctx, root)
}

fn scan_using(
    ctx: &Context<'_>,
    root: &Path,
    cached: Option<&BTreeMap<String, Value>>,
) -> Result<Lockfile> {
    let mut lock = Lockfile::default();
    let mut queue = VecDeque::from([String::new()]);
    while let Some(parent) = queue.pop_front() {
        let modules = root.join(&parent).join("node_modules");
        let entries = match fs::read_dir(&modules) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_dir() && !entry.file_type()?.is_symlink() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let mut names = Vec::new();
            if name.starts_with('@') && !entry.file_type()?.is_symlink() && entry.path().is_dir() {
                for child in fs::read_dir(entry.path())? {
                    let child = child?;
                    if !child.file_type()?.is_dir() && !child.file_type()?.is_symlink() {
                        continue;
                    }
                    names.push(format!("{name}/{}", child.file_name().to_string_lossy()));
                }
            } else {
                names.push(name);
            }
            for name in names {
                if !lockfile::valid_name(&name) {
                    continue;
                }
                let location = lockfile::child(&parent, &name);
                let path = root.join(&location);
                let symlink = fs::symlink_metadata(&path)?.file_type().is_symlink();
                let mut data = if let Some(data) = cached.and_then(|c| c.get(&location)) {
                    data.clone()
                } else {
                    manifest::read(&path)?.unwrap_or_else(Value::object)
                };
                let workspace = if symlink {
                    ctx.workspaces
                        .borrow()
                        .iter()
                        .find(|w| {
                            w.name == name
                                && fs::canonicalize(&path).ok()
                                    == fs::canonicalize(ctx.source_root.borrow().join(&w.relative))
                                        .ok()
                        })
                        .cloned()
                } else {
                    None
                };
                if let Some(workspace) = &workspace {
                    data.set("link", Value::Bool(true));
                    data.set("tnpmWorkspace", Value::from(workspace.relative.as_str()));
                }
                lock.packages.insert(location.clone(), data);
                if (!symlink || workspace.is_some())
                    && location.matches("node_modules/").count() < 128
                {
                    queue.push_back(location);
                }
                if lock.packages.len() > 50_000 {
                    bail!("installed graph exceeds 50,000 packages");
                }
            }
        }
    }
    Ok(lock)
}

fn link_bins(
    ctx: &Context<'_>,
    root: &Path,
    paths: &BTreeSet<String>,
    lock: &Lockfile,
) -> Result<()> {
    let mut bin_dirs = BTreeSet::from([root.join("node_modules/.bin")]);
    for path in paths {
        let package = root.join(path);
        let modules = if lockfile::name_at(path).starts_with('@') {
            package.parent().unwrap().parent().unwrap()
        } else {
            package.parent().unwrap()
        };
        bin_dirs.insert(modules.join(".bin"));
        if lock.packages.get(path).is_some_and(|e| flag(e, "link")) {
            bin_dirs.insert(package.join("node_modules/.bin"));
        }
    }
    for dir in &bin_dirs {
        if let Ok(relative) = dir.strip_prefix(root) {
            ensure_install_path(ctx, root, &relative.to_string_lossy(), lock)?;
        }
        // .bin is generated exclusively by package installation.
        remove_path(dir)?;
        fs::create_dir_all(dir)?;
    }
    for path in paths {
        let package = root.join(path);
        let entry = lock.packages.get(path);
        // Lock entries already carry `bin`; avoid re-reading and parsing every
        // installed manifest just to relink executables.
        let bins = match entry.and_then(|entry| entry.get("bin")) {
            Some(bin) => scripts::bins_value(
                Some(bin),
                entry
                    .and_then(|entry| entry.str("name"))
                    .unwrap_or_else(|| lockfile::name_at(path)),
            ),
            None => match manifest::read(&package)? {
                Some(data) => scripts::bins(&data),
                None => continue,
            },
        };
        if bins.is_empty() {
            continue;
        }
        let modules = if lockfile::name_at(path).starts_with('@') {
            package.parent().unwrap().parent().unwrap()
        } else {
            package.parent().unwrap()
        };
        let dir = modules.join(".bin");
        fs::create_dir_all(&dir)?;
        let package_root = fs::canonicalize(&package)?;
        for (name, target) in bins {
            if !store::valid_bin(&name, &target) {
                bail!("unsafe bin entry: {name} -> {target}");
            }
            let source = package.join(&target);
            if !source.is_file() {
                continue;
            }
            let canonical = fs::canonicalize(&source)?;
            if !canonical.starts_with(&package_root) {
                bail!("bin target escapes package");
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::{PermissionsExt, symlink};
                let mode = fs::metadata(&canonical)?.permissions().mode();
                if mode & 0o111 != 0o111 {
                    store::detach_file(&canonical)?;
                    fs::set_permissions(&canonical, fs::Permissions::from_mode(mode | 0o111))?;
                }
                let destination = dir.join(&name);
                if fs::symlink_metadata(&destination).is_ok() {
                    continue;
                }
                let relative = PathBuf::from("..")
                    .join(lockfile::name_at(path))
                    .join(target);
                symlink(relative, destination)?;
            }
            #[cfg(windows)]
            {
                fs::write(
                    dir.join(format!("{name}.cmd")),
                    format!("@echo off\r\nnode \"{}\" %*\r\n", source.display()),
                )?;
            }
        }
    }
    Ok(())
}

fn detach_graph(ctx: &Context<'_>, root: &Path, lock: &Lockfile) -> Result<()> {
    store::detach_tree(&root.join("node_modules"), 0)?;
    for entry in lock.packages.values().filter(|entry| flag(entry, "link")) {
        store::detach_tree(
            &super::sources::workspace_target(ctx, entry)?.join("node_modules"),
            0,
        )?;
    }
    Ok(())
}

const ROOT_POSTINSTALL_EVENTS: [&str; 6] = [
    "install",
    "postinstall",
    "prepublish",
    "preprepare",
    "prepare",
    "postprepare",
];

fn root_runs_postinstall_hooks(root: &Path, manifest: &Value) -> bool {
    ROOT_POSTINSTALL_EVENTS
        .iter()
        .any(|event| manifest.get("scripts").and_then(|s| s.str(event)).is_some())
        || scripts::implicit_native(root, manifest)
}

fn predicts_dependency_hook(ctx: &Context<'_>, trust: &super::trust::Trust, entry: &Value) -> bool {
    if !flag(entry, "link") && !trust.trusts_name(entry) {
        return false;
    }
    if let Some(source) = entry.str("resolved").and_then(|s| s.strip_prefix("file:")) {
        let directory = ctx.source_root.borrow().join(source);
        if directory.is_dir() {
            return manifest::read(&directory)
                .ok()
                .flatten()
                .is_some_and(|data| {
                    trust.allows(entry, &data)
                        && super::trust::Trust::has_scripts(&directory, &data, entry)
                });
        }
        return flag(entry, "hasInstallScript");
    }
    flag(entry, "hasInstallScript") || entry.get("tnpmSpec").is_some()
}

struct HookTask {
    path: String,
    directory: PathBuf,
    data: Value,
    fingerprint: Value,
    is_workspace: bool,
    optional: bool,
    tnpm_spec: bool,
}

fn run_dependency_hooks(
    directory: &Path,
    data: &Value,
    tnpm_spec: bool,
    engine: crate::engine::Engine,
    sandbox: bool,
) -> Result<()> {
    for event in ["preinstall", "install", "postinstall", "prepare"] {
        if event == "prepare" && !tnpm_spec {
            continue;
        }
        let native = event == "install" && scripts::implicit_native(directory, data);
        if data.get("scripts").and_then(|s| s.str(event)).is_none() && !native {
            continue;
        }
        if native {
            scripts::native_build_with_sandbox(
                directory,
                data,
                scripts::OutputMode::QuietOnSuccess,
                engine,
                sandbox,
            )?;
        } else {
            scripts::dependency_lifecycle_with_mode(
                directory,
                data,
                event,
                scripts::OutputMode::QuietOnSuccess,
                engine,
                sandbox,
            )?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_hook_result(
    ctx: &Context<'_>,
    root: &Path,
    lock: &Lockfile,
    manifest: &Value,
    selected: &mut BTreeSet<String>,
    builds: &mut BTreeMap<String, Value>,
    task: &HookTask,
    result: Result<()>,
) -> Result<()> {
    match result {
        Ok(()) => {
            if selected.contains(&task.path) {
                builds.insert(task.path.clone(), task.fingerprint.clone());
            }
            Ok(())
        }
        Err(error) => {
            if !task.optional {
                return Err(error);
            }
            crate::util::style::progress::message(format_args!(
                "tnpm: skipped optional {}: {error:#}",
                task.path
            ));
            selected.remove(&task.path);
            let previous = selected.clone();
            retain_reachable(lock, manifest, selected)?;
            remove_path(&task.directory)?;
            for removed in previous.difference(selected) {
                remove_path(&root.join(removed))?;
            }
            link_bins(ctx, root, selected, lock)?;
            Ok(())
        }
    }
}

pub(super) async fn materialize(
    ctx: &Context<'_>,
    root: &Path,
    manifest: &Value,
    lock: &Lockfile,
    clean: bool,
) -> Result<()> {
    let mut profile = crate::profile::Profile::new("materialize");
    ctx.warn_peers(lock);
    super::platform::engines(ctx, manifest, "root")?;
    if !super::platform::compatible(manifest) {
        bail!("EBADPLATFORM: unsupported OS/CPU/libc for root");
    }
    let scripts_enabled = !ctx.options.ignore_scripts && !ctx.config.enabled("ignore-scripts");
    let trust = super::trust::Trust::new(manifest, ctx.options)?;
    let mut selected = BTreeSet::new();
    for (path, entry) in &lock.packages {
        if path.is_empty() || ctx.omit(entry) {
            continue;
        }
        if !super::platform::compatible(entry) {
            if flag(entry, "optional") {
                continue;
            }
            bail!("EBADPLATFORM: unsupported OS/CPU/libc for {path}");
        }
        if let Err(error) = super::platform::engines(ctx, entry, path) {
            if flag(entry, "optional") {
                continue;
            }
            return Err(error);
        }
        selected.insert(path.clone());
    }
    retain_reachable(lock, manifest, &mut selected)?;
    let was_isolated = super::isolated::active(root);
    if was_isolated {
        // An isolated graph cannot be scanned or mutated as a hoisted tree.
        ensure_safe_parents(root, "node_modules")?;
        // Validate lock-provided workspace links before destroying the tree.
        for (path, entry) in &lock.packages {
            if !path.is_empty() && flag(entry, "link") {
                super::sources::workspace_target(ctx, entry)?;
            }
        }
        remove_path(&root.join("node_modules"))?;
    }
    let clean = clean || was_isolated;
    ensure_safe_parents(root, "node_modules")?;
    // Validate all paths before mutating the tree.
    for path in lock.packages.keys().filter(|p| !p.is_empty()) {
        ensure_install_path(ctx, root, path, lock)?;
        if flag(&lock.packages[path], "link") {
            super::sources::workspace_target(ctx, &lock.packages[path])?;
        }
    }
    let mut builds = if clean {
        BTreeMap::new()
    } else {
        build_state(root)
    };
    let reachable_count = selected.len();
    profile.mark("validation_ms");
    if ctx.config.get("node-linker") == Some("isolated")
        && super::isolated::try_install(ctx, root, manifest, lock, &mut selected, scripts_enabled)
            .await?
    {
        return Ok(());
    }
    if clean {
        let mut workspace_modules = BTreeSet::new();
        for path in &selected {
            let entry = &lock.packages[path];
            if flag(entry, "link") {
                let target = super::sources::workspace_target(ctx, entry)?;
                ensure_safe_parents(&target, "node_modules")?;
                workspace_modules.insert(target.join("node_modules"));
            }
        }
        remove_path(&root.join("node_modules"))?;
        for modules in workspace_modules {
            remove_path(&modules)?;
        }
    }
    if scripts_enabled {
        if manifest
            .get("scripts")
            .and_then(|s| s.str("preinstall"))
            .is_some()
        {
            detach_graph(ctx, root, lock)?;
        }
        ctx.lifecycle(root, manifest, "preinstall")?;
    }
    let modules = root.join("node_modules");
    let modules_existed = modules.try_exists()?;
    fs::create_dir_all(&modules)?;
    let installed = scan(ctx, root)?;
    let mut changed = BTreeSet::new();
    let mut jobs: BTreeSet<_> = selected
        .iter()
        .filter(|path| {
            let entry = &lock.packages[*path];
            if entry
                .str("resolved")
                .is_some_and(|s| s.starts_with("file:"))
            {
                return true;
            }
            !installed.packages.get(*path).is_some_and(|data| {
                data.str("version") == entry.str("version")
                    && root.join(path).join("package.json").is_file()
                    && ["resolved", "integrity"]
                        .iter()
                        .all(|key| data.get(key).is_none() || data.get(key) == entry.get(key))
            })
        })
        .cloned()
        .collect();
    for path in &selected {
        let mut parent = lockfile::parent(path);
        while !parent.is_empty() {
            if jobs.contains(parent) {
                jobs.insert(path.clone());
                break;
            }
            parent = lockfile::parent(parent);
        }
    }
    let jobs: Vec<_> = jobs.into_iter().collect();
    ctx.progress
        .start_many(Phase::Preparing, jobs.iter().map(String::as_str));
    // Clone cached packages or download/decompress concurrently, then commit parent-first.
    let stage =
        root.join("node_modules")
            .join(format!(".tnpm-stage-{}-{}", std::process::id(), unique()));
    if !jobs.is_empty() {
        fs::create_dir(&stage)?;
    }
    let root_runs_hook = scripts_enabled && root_runs_postinstall_hooks(root, manifest);
    let mut import_method = store::ImportMethod::configured(ctx);
    // Source manifests and lock metadata predict private staging; installed manifests authorize hooks.
    if root_runs_hook
        || (scripts_enabled
            && !jobs.is_empty()
            && selected.iter().any(|path| {
                let entry = &lock.packages[path];
                (jobs.binary_search(path).is_ok() || !builds.contains_key(path))
                    && predicts_dependency_hook(ctx, &trust, entry)
            }))
    {
        import_method = import_method.private();
    }
    let mut detached = import_method == import_method.private()
        && !modules_existed
        && !lock.packages.values().any(|entry| flag(entry, "link"));
    profile.mark("scan_schedule_ms");
    let result = async {
        let results: Vec<_> = stream::iter(jobs.iter().enumerate().map(|(i, path)| {
            let destination = stage.join(i.to_string());
            async move {
                let entry = &lock.packages[path];
                let result = async {
                    if super::bundles::prepare(ctx, entry, &destination).await?
                        || super::sources::prepare(ctx, entry, &destination).await?
                    {
                        super::bundles::strip_modules(entry, &destination)?;
                        return Ok::<_, anyhow::Error>(());
                    }
                    let package_cache = package_cache_path(ctx, entry, path);
                    if let Some(cached) = package_cache
                        .as_deref()
                        .and_then(|cache| cached_package(cache, entry.str("integrity")))
                    {
                        let dest = destination.clone();
                        let clones = ctx.clones.clone();
                        let cache_hit = tokio::task::spawn_blocking(move || {
                            clones.import_tree(&cached, &dest, import_method)
                        })
                        .await?;
                        if cache_hit.is_ok() {
                            super::bundles::strip_modules(entry, &destination)?;
                            return Ok::<_, anyhow::Error>(());
                        }
                        // A stale/partially damaged extracted cache is only an
                        // optimization failure; fall back to the verified tarball.
                        remove_path(&destination)?;
                    }
                    let bytes = tarball(ctx, entry).await?;
                    let dest = destination.clone();
                    let cache = package_cache.clone();
                    let integrity = entry.str("integrity").map(str::to_owned);
                    let clones = ctx.clones.clone();
                    tokio::task::spawn_blocking(move || -> Result<()> {
                        fs::create_dir_all(&dest)?;
                        unpack(&bytes, &dest).context("could not unpack tarball")?;
                        if let Some(cache) = cache {
                            let missing = !cache.exists();
                            match cache_extracted_package(
                                &dest,
                                &cache,
                                integrity.as_deref(),
                                &clones,
                            ) {
                                Err(error) => crate::util::style::progress::message(format_args!(
                                    "tnpm: could not cache extracted package: {error}"
                                )),
                                Ok(())
                                    if missing
                                        && matches!(
                                            import_method,
                                            store::ImportMethod::Auto
                                                | store::ImportMethod::Hardlink
                                        ) =>
                                {
                                    if let Some(cached) =
                                        cached_package(&cache, integrity.as_deref())
                                    {
                                        remove_path(&dest)?;
                                        clones.import_tree(&cached, &dest, import_method)?;
                                    }
                                }
                                Ok(()) => {}
                            }
                        }
                        Ok(())
                    })
                    .await
                    .context("package extraction task failed")??;
                    super::bundles::strip_modules(entry, &destination)?;
                    Ok::<_, anyhow::Error>(())
                }
                .await
                .with_context(|| format!("could not prepare {path}"));
                ctx.progress.complete(Phase::Preparing, path);
                (path.clone(), destination, result)
            }
        }))
        .buffer_unordered(CONCURRENCY)
        .collect()
        .await;
        profile.mark("prepare_ms");
        let mut prepared = BTreeMap::new();
        for (path, destination, result) in results {
            match result {
                Ok(()) => {
                    prepared.insert(path, destination);
                }
                Err(e) if flag(&lock.packages[&path], "optional") => {
                    crate::util::style::progress::message(format_args!(
                        "tnpm: skipped optional {path}: {e:#}"
                    ));
                    selected.remove(&path);
                }
                Err(e) => return Err(e),
            }
        }
        if selected.len() != reachable_count {
            retain_reachable(lock, manifest, &mut selected)?;
            prepared.retain(|path, _| selected.contains(path));
        }
        ctx.progress
            .start_many(Phase::Linking, prepared.keys().map(String::as_str));
        // BTree order guarantees parent locations precede their nested packages.
        for (path, source) in prepared {
            let destination = root.join(&path);
            ensure_install_path(ctx, root, &path, lock)?;
            remove_path(&destination)?;
            fs::create_dir_all(destination.parent().unwrap())?;
            fs::rename(source, destination)?;
            ctx.progress.complete(Phase::Linking, &path);
            changed.insert(path);
        }
        for path in installed.packages.keys().rev() {
            if !selected.contains(path) {
                ctx.progress.start(Phase::Removing, path);
                ensure_install_path(ctx, root, path, lock)?;
                remove_path(&root.join(path))?;
                ctx.progress.complete(Phase::Removing, path);
            }
        }
        profile.mark("placement_ms");
        let tree_unchanged = changed.is_empty() && installed.packages.keys().eq(selected.iter());
        let bins_exist = selected.iter().all(|path| {
            let data = &lock.packages[path];
            let modules = root.join(lockfile::parent(path)).join("node_modules/.bin");
            scripts::bins(data)
                .iter()
                .all(|(name, _)| modules.join(name).is_file())
        });
        if !tree_unchanged || !bins_exist {
            link_bins(ctx, root, &selected, lock)?;
        }
        profile.mark("bins_ms");
        if scripts_enabled {
            // Nested dependencies first; all binaries already exist before any lifecycle hook.
            let mut order: Vec<_> = selected.iter().cloned().collect();
            order.sort_by_cached_key(|p| std::cmp::Reverse(p.matches("node_modules/").count()));
            let mut groups: BTreeMap<usize, Vec<HookTask>> = BTreeMap::new();
            for path in &order {
                if !selected.contains(path) {
                    continue;
                }
                let directory = root.join(path);
                let entry = &lock.packages[path];
                // Lock metadata predicts hooks; only read manifests for entries that can
                // possibly have one (scripts, source prepare, workspaces, implicit gyp).
                if !flag(entry, "hasInstallScript")
                    && entry.str("tnpmSpec").is_none()
                    && !flag(entry, "link")
                    && !directory.join("binding.gyp").is_file()
                {
                    continue;
                }
                if let Some(data) = manifest::read(&directory)? {
                    if !super::trust::Trust::has_scripts(&directory, &data, entry) {
                        continue;
                    }
                    if !trust.allows(entry, &data) {
                        super::trust::Trust::warn(path, &data);
                        builds.remove(path);
                        continue;
                    }
                    let fingerprint = build_fingerprint(ctx, entry, &data, &directory);
                    if !changed.contains(path) && builds.get(path) == Some(&fingerprint) {
                        continue;
                    }
                    groups
                        .entry(path.matches("node_modules/").count())
                        .or_default()
                        .push(HookTask {
                            path: path.clone(),
                            directory,
                            data,
                            fingerprint,
                            is_workspace: flag(entry, "link"),
                            optional: flag(entry, "optional"),
                            tnpm_spec: entry.str("tnpmSpec").is_some(),
                        });
                }
            }
            // A trusted hook can write anywhere under the tree, so packages
            // still sharing inodes with the cache must be detached first.
            if !detached && groups.values().any(|tasks| !tasks.is_empty()) {
                detach_graph(ctx, root, lock)?;
                detached = true;
            }
            let concurrency = std::thread::available_parallelism()
                .map_or(4, std::num::NonZeroUsize::get)
                .min(8);
            // Deeper packages first, preserving the sequential order within each depth.
            for tasks in groups.into_values().rev() {
                if tasks.len() == 1 || tasks.iter().any(|task| task.is_workspace) {
                    for task in tasks {
                        let mut result = Ok(());
                        for event in ["preinstall", "install", "postinstall", "prepare"] {
                            if event == "prepare" && !task.tnpm_spec {
                                continue;
                            }
                            let outcome = if task.is_workspace {
                                ctx.lifecycle(&task.directory, &task.data, event)
                            } else {
                                ctx.dependency_lifecycle(&task.directory, &task.data, event)
                            };
                            if let Err(error) = outcome {
                                result = Err(error);
                                break;
                            }
                        }
                        apply_hook_result(
                            ctx,
                            root,
                            lock,
                            manifest,
                            &mut selected,
                            &mut builds,
                            &task,
                            result,
                        )?;
                    }
                    continue;
                }
                let engine = ctx.engine;
                let sandbox = ctx.build_sandbox();
                let mut results = Vec::with_capacity(tasks.len());
                for chunk in tasks.chunks(concurrency) {
                    let chunk_results = std::thread::scope(|scope| {
                        let handles: Vec<_> = chunk
                            .iter()
                            .map(|task| {
                                let directory = &task.directory;
                                let data = &task.data;
                                let tnpm_spec = task.tnpm_spec;
                                scope.spawn(move || {
                                    run_dependency_hooks(
                                        directory, data, tnpm_spec, engine, sandbox,
                                    )
                                })
                            })
                            .collect();
                        handles
                            .into_iter()
                            .map(|handle| {
                                handle.join().unwrap_or_else(|_| {
                                    Err(anyhow::anyhow!("dependency script runner panicked"))
                                })
                            })
                            .collect::<Vec<_>>()
                    });
                    results.extend(chunk_results);
                }
                for (task, result) in tasks.into_iter().zip(results) {
                    apply_hook_result(
                        ctx,
                        root,
                        lock,
                        manifest,
                        &mut selected,
                        &mut builds,
                        &task,
                        result,
                    )?;
                }
            }
            if !detached && root_runs_postinstall_hooks(root, manifest) {
                detach_graph(ctx, root, lock)?;
            }
            for event in ROOT_POSTINSTALL_EVENTS {
                ctx.lifecycle(root, manifest, event)?;
            }
        }
        if ctx.config.get("node-linker") == Some("isolated") {
            super::isolated::convert(ctx, root, manifest, lock, &selected)?;
        }
        profile.mark("hooks_ms");
        builds.retain(|path, _| {
            selected.contains(path) && (scripts_enabled || !changed.contains(path))
        });
        let files = super::verify::fingerprints(root, lock, &selected)?;
        lock.write_hidden(root, manifest, Some(&selected), &builds, &files)?;
        profile.mark("hidden_lock_ms");
        Ok(())
    }
    .await;
    if !jobs.is_empty() {
        let _ = fs::remove_dir_all(&stage);
    }
    result?;
    if super::materialize_summary(ctx.options) {
        summary(ctx.options, "installed", changed.len());
    }
    Ok(())
}

fn rebuild_isolated(ctx: &Context<'_>, root: &Path) -> Result<()> {
    let project = manifest::read(root)?.context("rebuild requires package.json")?;
    let lock = Lockfile::read(root)?.context("rebuild requires tnpm-lock.json")?;
    let trust = super::trust::Trust::new(&project, ctx.options)?;
    let (entries, _) = hidden_entries(root).context("isolated install state is missing")?;
    let installed: BTreeMap<String, Value> = entries
        .into_iter()
        .filter(|(path, _)| !path.is_empty() && lockfile::valid_location(path))
        .collect();
    let all: BTreeSet<String> = installed.keys().cloned().collect();
    let mut targets = BTreeSet::new();
    if ctx.options.arguments.is_empty() {
        targets = all.clone();
    } else {
        for query in &ctx.options.arguments {
            let mut found = false;
            for (path, entry) in &installed {
                if crate::spec::matches_query(query, path, entry)? {
                    targets.insert(path.clone());
                    found = true;
                }
            }
            anyhow::ensure!(found, "no installed dependency matches: {query}");
        }
    }
    for path in &all {
        let entry = &installed[path];
        if flag(entry, "link") {
            super::sources::workspace_target(ctx, entry)?;
        }
    }
    let enabled = !ctx.options.ignore_scripts && !ctx.config.enabled("ignore-scripts");
    let mut builds = build_state(root);
    let mut count = 0usize;
    let mut touched = BTreeSet::new();
    if enabled {
        let mut detached = false;
        let mut ordered: Vec<_> = targets.into_iter().collect();
        ordered.sort_by_cached_key(|p| std::cmp::Reverse(p.matches("node_modules/").count()));
        for path in ordered {
            let entry = &installed[&path];
            let (directory, is_workspace) = if flag(entry, "link") {
                (super::sources::workspace_target(ctx, entry)?, true)
            } else {
                (super::isolated::package_path(root, &path), false)
            };
            let Some(data) = manifest::read(&directory)? else {
                continue;
            };
            if !super::trust::Trust::has_scripts(&directory, &data, entry) {
                continue;
            }
            if !trust.allows(entry, &data) {
                super::trust::Trust::warn(&path, &data);
                builds.remove(&path);
                continue;
            }
            if !detached {
                for installed_path in &all {
                    let installed_entry = &installed[installed_path];
                    if flag(installed_entry, "link") {
                        let target = super::sources::workspace_target(ctx, installed_entry)?;
                        store::detach_tree(&target, 0)?;
                    } else {
                        store::detach_tree(
                            &super::isolated::package_path(root, installed_path),
                            0,
                        )?;
                    }
                }
                detached = true;
            }
            for event in ["preinstall", "install", "postinstall", "prepare"] {
                if event == "prepare" && entry.get("tnpmSpec").is_none() {
                    continue;
                }
                if is_workspace {
                    ctx.lifecycle(&directory, &data, event)?;
                } else {
                    ctx.dependency_lifecycle(&directory, &data, event)?;
                }
            }
            if !is_workspace {
                touched.insert(path.clone());
            }
            builds.insert(
                path.clone(),
                build_fingerprint(ctx, entry, &data, &directory),
            );
            count += 1;
        }
    }
    if !touched.is_empty() {
        let store = Path::new(ctx.config.get("store-dir").context("missing store-dir")?);
        for path in &touched {
            let directory = super::isolated::package_path(root, path);
            remove_path(&directory.join("node_modules"))?;
            super::hardlinks::link_package(&directory, store)?;
        }
    }
    super::isolated::refresh(ctx, root, &project, &lock, &all)?;
    builds.retain(|path, _| all.contains(path));
    let files = super::verify::fingerprints(root, &lock, &all)?;
    lock.write_hidden(root, &project, Some(&all), &builds, &files)?;
    summary(ctx.options, "rebuilt", count);
    Ok(())
}

pub(super) fn rebuild(ctx: &Context<'_>, root: &Path) -> Result<()> {
    anyhow::ensure!(
        ctx.options.passthrough.is_empty(),
        "unexpected arguments after --"
    );
    anyhow::ensure!(
        !ctx.options.lock_only,
        "rebuild does not support --package-lock-only"
    );
    if super::isolated::active(root) {
        return rebuild_isolated(ctx, root);
    }
    let project = manifest::read(root)?.context("rebuild requires package.json")?;
    let trust = super::trust::Trust::new(&project, ctx.options)?;
    let mut installed = snapshot(ctx, root)?;
    // Scanned manifests do not have source identities; retain them from a matching lock.
    if let Some(lock) = Lockfile::read(root)? {
        for (path, data) in &mut installed.packages {
            if let Some(entry) = lock
                .packages
                .get(path)
                .filter(|e| e.str("version") == data.str("version"))
            {
                for key in ["name", "resolved", "integrity", "tnpmSpec"] {
                    if let Some(value) = entry.get(key) {
                        data.set(key, value.clone());
                    }
                }
            }
        }
    }
    let all: BTreeSet<_> = installed.packages.keys().cloned().collect();
    let mut selected = BTreeSet::new();
    if ctx.options.arguments.is_empty() {
        selected = all.clone();
    } else {
        for query in &ctx.options.arguments {
            let mut found = false;
            for (path, entry) in &installed.packages {
                if crate::spec::matches_query(query, path, entry)? {
                    selected.insert(path.clone());
                    found = true;
                }
            }
            anyhow::ensure!(found, "no installed dependency matches: {query}");
        }
    }
    // Reject symlink escapes before relinking binaries or executing any hook.
    for path in &all {
        ensure_install_path(ctx, root, path, &installed)?;
    }
    let mut order: Vec<_> = selected.into_iter().collect();
    order.sort_by_cached_key(|p| std::cmp::Reverse(p.matches("node_modules/").count()));
    link_bins(ctx, root, &all, &installed)?;
    let enabled = !ctx.options.ignore_scripts && !ctx.config.enabled("ignore-scripts");
    let mut builds = build_state(root);
    // A failed rebuild must not leave an old successful-build marker behind.
    remove_path(&root.join("node_modules/.tnpm-lock.json"))?;
    let mut count = 0;
    let mut detached = false;
    if enabled {
        for path in order {
            let directory = root.join(&path);
            let data = manifest::read(&directory)?.context("installed dependency disappeared")?;
            let entry = &installed.packages[&path];
            if !super::trust::Trust::has_scripts(&directory, &data, entry) {
                continue;
            }
            if !trust.allows(entry, &data) {
                super::trust::Trust::warn(&path, &data);
                builds.remove(&path);
                continue;
            }
            if !detached {
                detach_graph(ctx, root, &installed)?;
                detached = true;
            }
            for event in ["preinstall", "install", "postinstall", "prepare"] {
                if event == "prepare" && entry.get("tnpmSpec").is_none() {
                    continue;
                }
                if flag(entry, "link") {
                    ctx.lifecycle(&directory, &data, event)?;
                } else {
                    ctx.dependency_lifecycle(&directory, &data, event)?;
                }
            }
            builds.insert(
                path.clone(),
                build_fingerprint(ctx, entry, &data, &directory),
            );
            count += 1;
        }
    }
    // Re-scan after hooks and refresh binaries without losing successful build state.
    let refreshed = scan(ctx, root)?;
    for path in refreshed.packages.keys() {
        ensure_install_path(ctx, root, path, &refreshed)?;
    }
    let paths = refreshed.packages.keys().cloned().collect();
    link_bins(ctx, root, &paths, &refreshed)?;
    builds.retain(|path, _| refreshed.packages.contains_key(path));
    let files = super::verify::fingerprints(root, &refreshed, &paths)?;
    refreshed.write_hidden(root, &project, None, &builds, &files)?;
    summary(ctx.options, "rebuilt", count);
    Ok(())
}

fn prune_isolated(ctx: &Context<'_>, root: &Path) -> Result<()> {
    if ctx.options.lock_only {
        bail!("prune --package-lock-only is not supported");
    }
    let manifest = manifest::read(root)?.context("package.json not found")?;
    let (manifest, _) = super::sources::effective(root, &manifest)?;
    let mut lock = Lockfile::read(root)?.context("prune requires tnpm-lock.json")?;
    let (entries, _) = hidden_entries(root).context("isolated install state is missing")?;
    let installed: BTreeMap<String, Value> = entries
        .into_iter()
        .filter(|(path, _)| !path.is_empty() && lockfile::valid_location(path))
        .collect();
    let all: BTreeSet<String> = installed.keys().cloned().collect();
    let used = lock.reachable_with(&manifest, false, ctx.peer_policy())?;
    let mut retained = BTreeSet::new();
    let mut removed = 0usize;
    for path in &all {
        let entry = &installed[path];
        let filtered = !ctx.options.arguments.is_empty()
            && !ctx
                .options
                .arguments
                .iter()
                .any(|name| name == lockfile::name_at(path));
        if (!used.contains(path) || ctx.omit(entry)) && !filtered {
            if !flag(entry, "link") {
                remove_path(&super::isolated::package_path(root, path))?;
            }
            removed += 1;
        } else {
            retained.insert(path.clone());
        }
    }
    // Remove extraneous top-level entries that were not installed by tnpm.
    let direct: BTreeSet<String> = retained
        .iter()
        .filter(|path| path.matches("node_modules/").count() == 1)
        .map(|path| lockfile::name_at(path).to_owned())
        .collect();
    if let Ok(entries) = fs::read_dir(root.join("node_modules")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if name.starts_with('@') && entry.path().is_dir() {
                let mut remaining = 0usize;
                for child in fs::read_dir(entry.path())?.flatten() {
                    let package = format!("{name}/{}", child.file_name().to_string_lossy());
                    if direct.contains(&package) {
                        remaining += 1;
                    } else {
                        remove_path(&child.path())?;
                        removed += 1;
                    }
                }
                if remaining == 0 {
                    remove_path(&entry.path())?;
                }
            } else if !direct.contains(&name) {
                remove_path(&entry.path())?;
                removed += 1;
            }
        }
    }
    super::isolated::refresh(ctx, root, &manifest, &lock, &retained)?;
    lock.packages
        .retain(|path, _| path.is_empty() || used.contains(path));
    lock.classify_with(&manifest, ctx.peer_policy());
    if !ctx.options.no_save {
        lock.write(root, &manifest)?;
    }
    let mut builds = build_state(root);
    builds.retain(|path, _| retained.contains(path));
    let files = super::verify::fingerprints(root, &lock, &retained)?;
    lock.write_hidden(root, &manifest, Some(&retained), &builds, &files)?;
    summary(ctx.options, "removed", removed);
    Ok(())
}

pub(super) fn prune(ctx: &Context<'_>, root: &Path) -> Result<()> {
    if ctx.options.lock_only {
        bail!("prune --package-lock-only is not supported");
    }
    if !ctx.options.all && super::isolated::active(root) {
        return prune_isolated(ctx, root);
    }
    if ctx.options.all {
        if !ctx.options.arguments.is_empty() || ctx.options.omit.is_some() || ctx.options.production
        {
            bail!("prune --all cannot be combined with package names or --omit/--production");
        }
        let modules = root.join("node_modules");
        let count = if fs::symlink_metadata(&modules)
            .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
        {
            snapshot(ctx, root)?.packages.len()
        } else {
            0
        };
        remove_path(&modules)?;
        summary(ctx.options, "removed", count);
        return Ok(());
    }
    let manifest = manifest::read(root)?.context("package.json not found")?;
    let (manifest, _) = super::sources::effective(root, &manifest)?;
    let old = Lockfile::read(root)?;
    let mut installed = scan(ctx, root)?;
    let used = installed.reachable_with(&manifest, false, ctx.peer_policy())?;
    installed.classify_with(&manifest, ctx.peer_policy());
    let mut retained = BTreeSet::new();
    let mut removed = 0;
    for (path, entry) in installed.packages.iter().rev() {
        let filtered = !ctx.options.arguments.is_empty()
            && !ctx
                .options
                .arguments
                .iter()
                .any(|n| n == lockfile::name_at(path));
        if (!used.contains(path) || ctx.omit(entry)) && !filtered {
            ensure_install_path(ctx, root, path, &installed)?;
            remove_path(&root.join(path))?;
            removed += 1;
        } else {
            retained.insert(path.clone());
        }
    }
    // Parent removal may also remove previously retained nested extras.
    retained.retain(|path| root.join(path).join("package.json").is_file());
    if !ctx.options.lock_only {
        link_bins(ctx, root, &retained, &installed)?;
    }
    if let Some(mut lock) = old {
        let used = lock.reachable_with(&manifest, false, ctx.peer_policy())?;
        lock.packages
            .retain(|p, _| p.is_empty() || used.contains(p));
        lock.classify_with(&manifest, ctx.peer_policy());
        if !ctx.options.no_save {
            lock.write(root, &manifest)?;
        }
    }
    remove_path(&root.join("node_modules/.tnpm-lock.json"))?;
    summary(ctx.options, "removed", removed);
    Ok(())
}
