//! Per-command configuration, HTTP clients, and metadata memoization.
use super::flag;
use crate::{
    cli::Options,
    config::Config,
    engine::Engine,
    json::Value,
    lockfile, registry, scripts, spec,
    util::style::progress::{Phase, Progress},
};
use anyhow::{Context as _, Result, bail};
use rustc_hash::FxHashMap;
use std::{cell::RefCell, rc::Rc};

type PackageVersions = FxHashMap<(String, String, bool), Rc<Vec<Value>>>;

pub(super) struct Context<'a> {
    pub(super) clones: std::sync::Arc<super::store::CloneStrategy>,
    pub(super) options: &'a Options,
    pub(super) config: &'a Config,
    pub(super) engine: Engine,
    pub(super) progress: Progress,
    clients: RefCell<FxHashMap<(String, bool), reqwest::Client>>,
    versions: RefCell<PackageVersions>,
    pub(super) source_root: RefCell<std::path::PathBuf>,
    pub(super) workspaces: RefCell<Vec<crate::workspaces::Workspace>>,
    node_version: RefCell<Option<Option<String>>>,
    bun_version: RefCell<Option<Option<String>>>,
    pub(super) source_tarballs: RefCell<FxHashMap<String, Vec<u8>>>,
    version_cache: Option<std::path::PathBuf>,
}

impl<'a> Context<'a> {
    pub(super) fn new(options: &'a Options, config: &'a Config, manifest: Option<&Value>) -> Self {
        Self {
            clones: std::sync::Arc::default(),
            options,
            config,
            engine: Engine::select(config, manifest),
            progress: Progress::new(
                matches!(
                    options.command.as_str(),
                    "install" | "update" | "ci" | "uninstall" | "exec" | "create"
                ) && config.get("progress") != Some("false")
                    && !matches!(config.get("loglevel"), Some("silent" | "error" | "warn")),
            ),
            clients: RefCell::new(FxHashMap::default()),
            versions: RefCell::new(FxHashMap::default()),
            source_root: RefCell::new(std::env::current_dir().unwrap_or_default()),
            workspaces: RefCell::new(Vec::new()),
            node_version: RefCell::new(None),
            bun_version: RefCell::new(None),
            source_tarballs: RefCell::new(FxHashMap::default()),
            version_cache: config
                .get("store-dir")
                .and_then(|dir| std::path::Path::new(dir).parent())
                .map(|parent| parent.join("tool-versions")),
        }
    }

    pub(super) fn offline(&self) -> bool {
        self.options.offline || self.config.enabled("offline")
    }

    pub(super) fn minimum_release_age(&self) -> u64 {
        self.config
            .get("minimum-release-age")
            .and_then(|value| value.parse().ok())
            .unwrap_or(720)
    }

    pub(super) fn build_sandbox(&self) -> bool {
        self.config.enabled("build-sandbox")
    }
    pub(super) fn node_version(&self) -> Option<String> {
        if self.node_version.borrow().is_none() {
            *self.node_version.borrow_mut() = Some(super::platform::node_version(
                self.engine,
                self.version_cache.as_deref(),
            ));
        }
        self.node_version.borrow().as_ref().cloned().flatten()
    }
    pub(super) fn bun_version(&self) -> Option<String> {
        if self.bun_version.borrow().is_none() {
            *self.bun_version.borrow_mut() =
                Some(super::platform::bun_version(self.version_cache.as_deref()));
        }
        self.bun_version.borrow().as_ref().cloned().flatten()
    }
    pub(super) fn peer_policy(&self) -> lockfile::PeerPolicy {
        let strict = self.options.strict_peer_deps || self.config.enabled("strict-peer-deps");
        let legacy = self.options.legacy_peer_deps.unwrap_or_else(|| {
            if self.options.strict_peer_deps {
                false
            } else if let Some(value) = self.config.get("legacy-peer-deps") {
                value == "true"
            } else {
                false
            }
        });
        lockfile::PeerPolicy {
            legacy,
            strict,
            force: self.options.force || self.config.enabled("force"),
        }
    }
    pub(super) fn warn_peers(&self, lock: &lockfile::Lockfile) {
        for warning in lock.peer_warnings(self.peer_policy()) {
            crate::util::style::progress::message(format_args!(
                "tnpm: warning: overriding peer dependency: {}",
                warning.strip_prefix("ERESOLVE: ").unwrap_or(&warning)
            ));
        }
    }
    pub(super) fn lifecycle(
        &self,
        root: &std::path::Path,
        manifest: &Value,
        event: &str,
    ) -> Result<()> {
        let mode = if self.options.json {
            scripts::OutputMode::StdoutToStderr
        } else {
            scripts::OutputMode::Inherit
        };
        self.lifecycle_with_mode(root, manifest, event, mode, false)
    }

    pub(super) fn dependency_lifecycle(
        &self,
        root: &std::path::Path,
        manifest: &Value,
        event: &str,
    ) -> Result<()> {
        self.lifecycle_with_mode(
            root,
            manifest,
            event,
            scripts::OutputMode::QuietOnSuccess,
            self.build_sandbox(),
        )
    }

    fn lifecycle_with_mode(
        &self,
        root: &std::path::Path,
        manifest: &Value,
        event: &str,
        mode: scripts::OutputMode,
        sandbox: bool,
    ) -> Result<()> {
        let native = event == "install" && scripts::implicit_native(root, manifest);
        if manifest.get("scripts").and_then(|s| s.str(event)).is_none() && !native {
            return Ok(());
        }
        let label = format!("{} ({event})", root.display());
        self.progress.start(Phase::RunningScripts, &label);
        let result = if native {
            scripts::native_build_with_sandbox(root, manifest, mode, self.engine, sandbox)
        } else {
            scripts::lifecycle_with_sandbox(root, manifest, event, mode, self.engine, sandbox)
        };
        self.progress.complete(Phase::RunningScripts, &label);
        result
    }
    pub(super) fn client(&self, url: &reqwest::Url, tarball: bool) -> Result<reqwest::Client> {
        let key = (self.config.http_client_key(url), tarball);
        if let Some(client) = self.clients.borrow().get(&key) {
            return Ok(client.clone());
        }
        let client = self.config.http_client(url, tarball)?;
        self.clients.borrow_mut().insert(key, client.clone());
        Ok(client)
    }

    pub(super) async fn metadata(&self, name: &str, spec: &str) -> Result<Value> {
        self.metadata_selected(name, spec, true)
            .await?
            .last()
            .cloned()
            .with_context(|| format!("no matching version: {name}@{spec}"))
    }

    pub(super) async fn metadata_versions(&self, name: &str, spec: &str) -> Result<Rc<Vec<Value>>> {
        self.metadata_selected(name, spec, false).await
    }

    async fn metadata_selected(
        &self,
        name: &str,
        spec: &str,
        latest_only: bool,
    ) -> Result<Rc<Vec<Value>>> {
        if !lockfile::valid_name(name) {
            bail!("invalid package name: {name}");
        }
        let source_key = (name.to_owned(), spec.to_owned(), latest_only);
        if let Some(versions) = self.versions.borrow().get(&source_key) {
            return Ok(versions.clone());
        }
        if let Some(data) = super::sources::metadata(self, name, spec).await? {
            let data = super::bundles::hydrate(self, data).await?;
            let actual_name = data.str("name").map(str::to_owned);
            let data = Rc::new(vec![data]);
            if let Some(name) = actual_name {
                self.versions
                    .borrow_mut()
                    .insert((name, spec.to_owned(), latest_only), data.clone());
            }
            self.versions.borrow_mut().insert(source_key, data.clone());
            return Ok(data);
        }
        let (name, spec) = spec::registry_dependency(name, spec)?;
        let name = name.as_ref();
        let key = (name.to_owned(), spec.to_owned(), latest_only);
        if let Some(versions) = self.versions.borrow().get(&key) {
            return Ok(versions.clone());
        }
        if !lockfile::valid_name(name) {
            bail!("invalid package name: {name}");
        }
        let url = if name.starts_with("@jsr/") {
            crate::jsr::registry_url(self.config, name)?
        } else {
            self.config
                .registry_url(name, self.options.registry.as_deref())?
        };
        let authorization = self.config.authorization(&url)?;
        let label = format!("{name}@{spec}");
        self.progress.start(Phase::Resolving, &label);
        let min_age = self.minimum_release_age();
        let query = if min_age > 0 {
            registry::Query::versions_full(spec)
        } else {
            registry::Query::versions(spec, latest_only)
        };
        let result = async {
            if self.offline() {
                if self.config.authenticated(&url) {
                    bail!("ENOTCACHED: authenticated registry metadata is not cached");
                }
                registry::fetch_offline(&url, query)
            } else {
                registry::fetch_using(
                    url.clone(),
                    authorization.as_ref(),
                    query,
                    self.options.no_cache || self.config.authenticated(&url),
                    || self.client(&url, false),
                )
                .await
            }
        }
        .await;
        self.progress.complete(Phase::Resolving, &label);
        let package = result?;
        let time = package.metadata.get("time");
        let cutoff = min_age.checked_mul(60).map(|seconds| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs().saturating_sub(seconds))
                .unwrap_or(0)
        });
        let mut hydrated = Vec::with_capacity(package.versions.len());
        for data in package.versions {
            if let (Some(cutoff), Some(version)) = (cutoff, data.str("version"))
                && let Some(published) = time
                    .and_then(|t| t.get(version))
                    .and_then(crate::json::Value::string)
                    .and_then(crate::time::parse_rfc3339)
                && published > cutoff
            {
                continue;
            }
            hydrated.push(super::bundles::hydrate(self, data).await?);
        }
        if hydrated.is_empty() {
            bail!(
                "no matching version: {name}@{spec} (all candidates are younger than minimum-release-age={min_age} minutes)"
            );
        }
        let versions = Rc::new(hydrated);
        self.versions.borrow_mut().insert(key, versions.clone());
        if min_age > 0 {
            self.versions.borrow_mut().insert(
                (name.to_owned(), spec.to_owned(), !latest_only),
                versions.clone(),
            );
        }
        Ok(versions)
    }

    pub(super) fn omit(&self, data: &Value) -> bool {
        let omit = self
            .options
            .omit
            .as_deref()
            .or_else(|| self.config.get("omit"))
            .unwrap_or("");
        let include = self
            .options
            .include
            .as_deref()
            .or_else(|| self.config.get("include"))
            .unwrap_or("");
        let listed = |list: &str, kind: &str| list.split(',').any(|s| s.trim() == kind);
        let omitted = |kind: &str| listed(omit, kind) && !listed(include, kind);
        let dev = !listed(include, "dev")
            && (self.options.production
                || std::env::var("NODE_ENV").as_deref() == Ok("production"))
            || omitted("dev");
        let prod =
            omitted("prod") && !flag(data, "dev") && !flag(data, "optional") && !flag(data, "peer");
        (dev && flag(data, "dev"))
            || prod
            || (omitted("optional") && flag(data, "optional"))
            || (omitted("peer") && flag(data, "peer"))
    }
}
