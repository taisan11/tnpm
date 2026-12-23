//! Install-time supply-chain checks: OSV malicious-package lookup and
//! Bun-compatible security scanners.
use super::{context::Context, flag};
use crate::{json::Value, lockfile::Lockfile};
use anyhow::{Context as _, Result, bail, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

#[derive(Clone)]
struct Package {
    name: String,
    version: String,
    tarball: String,
    requested_range: String,
}

fn collect(lock: &Lockfile, ctx: &Context<'_>) -> Vec<Package> {
    let mut requested = BTreeMap::<String, String>::new();
    for (from, entry) in &lock.packages {
        for dep in crate::lockfile::dependencies(entry, from.is_empty()) {
            if let Some(location) = lock.resolve_dependency(from, &dep) {
                requested.entry(location).or_insert(dep.spec);
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut packages = Vec::new();
    for (path, entry) in &lock.packages {
        if path.is_empty()
            || flag(entry, "link")
            || entry.get("tnpmBundled").is_some()
            || entry.get("tnpmBundlePath").is_some()
            || ctx.omit(entry)
        {
            continue;
        }
        let Some(name) = entry
            .str("name")
            .or_else(|| Some(crate::lockfile::name_at(path)).filter(|name| !name.is_empty()))
        else {
            continue;
        };
        let Some(version) = entry.str("version") else {
            continue;
        };
        if !seen.insert((name.to_owned(), version.to_owned())) {
            continue;
        }
        let tarball = entry.str("resolved").unwrap_or("").to_owned();
        let requested_range = requested
            .get(path)
            .cloned()
            .unwrap_or_else(|| version.to_owned());
        packages.push(Package {
            name: name.to_owned(),
            version: version.to_owned(),
            tarball,
            requested_range,
        });
    }
    packages
}

pub(super) async fn check(ctx: &Context<'_>, manifest: &Value, lock: &Lockfile) -> Result<()> {
    let packages = collect(lock, ctx);
    if packages.is_empty() {
        return Ok(());
    }
    osv_check(ctx, &packages).await?;
    scanner_check(ctx, &packages).await?;
    let _ = manifest;
    Ok(())
}

async fn osv_check(ctx: &Context<'_>, packages: &[Package]) -> Result<()> {
    let mode = ctx.config.get("advisory-check").unwrap_or("on");
    if mode == "off" {
        return Ok(());
    }
    if ctx.offline() {
        if mode == "required" {
            bail!("advisory check requires network access with --offline");
        }
        return Ok(());
    }
    let endpoint = ctx
        .config
        .get("advisory-url")
        .unwrap_or("https://api.osv.dev/v1/querybatch");
    let url = reqwest::Url::parse(endpoint).context("invalid advisory-url")?;
    let client = ctx.config.audit_client(&url)?;
    let default_endpoint = url.host_str() == Some("api.osv.dev");
    let registry_packages: Vec<_> = packages
        .iter()
        .filter(|package| {
            let Ok(url) = reqwest::Url::parse(&package.tarball) else {
                return false;
            };
            if !matches!(url.scheme(), "http" | "https") {
                return false;
            }
            // Private registries are not sent to the public OSV endpoint.
            !default_endpoint || url.host_str() == Some("registry.npmjs.org")
        })
        .collect();
    if registry_packages.is_empty() {
        return Ok(());
    }
    let mut findings = Vec::new();
    for chunk in registry_packages.chunks(500) {
        let queries = chunk
            .iter()
            .map(|package| {
                let mut query = Value::object();
                let mut pkg = Value::object();
                pkg.set("name", Value::from(package.name.as_str()));
                pkg.set("ecosystem", Value::from("npm"));
                query.set("package", pkg);
                query.set("version", Value::from(package.version.as_str()));
                query
            })
            .collect();
        let mut payload = Value::object();
        payload.set("queries", Value::Array(queries));
        let response = client
            .post(url.clone())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(reqwest::header::ACCEPT, "application/json")
            .body(payload.pretty())
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) if mode == "required" => {
                bail!("ERR_ADVISORY_CHECK_FAILED: {error}");
            }
            Err(error) => {
                crate::util::style::progress::message(format_args!(
                    "tnpm: warning: could not check known malicious packages: {error}"
                ));
                return Ok(());
            }
        };
        if !response.status().is_success() {
            let error = format!("unexpected advisory HTTP status {}", response.status());
            if mode == "required" {
                bail!("ERR_ADVISORY_CHECK_FAILED: {error}");
            }
            crate::util::style::progress::message(format_args!(
                "tnpm: warning: could not check known malicious packages: {error}"
            ));
            return Ok(());
        }
        let body = response.text().await?;
        let parsed = match Value::parse(&body) {
            Ok(parsed) => parsed,
            Err(error) => {
                if mode == "required" {
                    bail!("ERR_ADVISORY_CHECK_FAILED: invalid advisory response: {error}");
                }
                crate::util::style::progress::message(format_args!(
                    "tnpm: warning: invalid advisory response: {error}"
                ));
                return Ok(());
            }
        };
        let Some(Value::Array(results)) = parsed.get("results") else {
            let error = "advisory response has no results array";
            if mode == "required" {
                bail!("ERR_ADVISORY_CHECK_FAILED: {error}");
            }
            crate::util::style::progress::message(format_args!("tnpm: warning: {error}"));
            return Ok(());
        };
        if results.len() != chunk.len() {
            let error = "advisory response length mismatch";
            if mode == "required" {
                bail!("ERR_ADVISORY_CHECK_FAILED: {error}");
            }
            crate::util::style::progress::message(format_args!("tnpm: warning: {error}"));
            return Ok(());
        }
        for (package, result) in chunk.iter().zip(results) {
            let Some(Value::Array(vulns)) = result.get("vulns") else {
                continue;
            };
            for vuln in vulns {
                let id = vuln.str("id").unwrap_or("");
                let malicious =
                    id.starts_with("MAL-")
                        || vuln
                            .get("aliases")
                            .and_then(|aliases| match aliases {
                                Value::Array(items) => Some(items.iter().any(|item| {
                                    item.string().is_some_and(|s| s.starts_with("MAL-"))
                                })),
                                _ => None,
                            })
                            .unwrap_or(false);
                if malicious {
                    let summary = vuln
                        .str("summary")
                        .or_else(|| vuln.str("details"))
                        .unwrap_or("");
                    findings.push(format!(
                        "{}@{} ({}{})",
                        package.name,
                        package.version,
                        id,
                        if summary.is_empty() {
                            String::new()
                        } else {
                            format!(": {summary}")
                        }
                    ));
                }
            }
        }
    }
    if !findings.is_empty() {
        bail!(
            "ERR_MALICIOUS_PACKAGE: known malicious package advisory matched: {}",
            findings.join("; ")
        );
    }
    Ok(())
}

async fn scanner_check(ctx: &Context<'_>, packages: &[Package]) -> Result<()> {
    let scanner = ctx.config.get("security-scanner").unwrap_or("").trim();
    if scanner.is_empty() {
        return Ok(());
    }
    let input = Value::Array(
        packages
            .iter()
            .map(|package| {
                let mut item = Value::object();
                item.set("name", Value::from(package.name.as_str()));
                item.set("version", Value::from(package.version.as_str()));
                item.set(
                    "requestedRange",
                    Value::from(package.requested_range.as_str()),
                );
                item.set("tarball", Value::from(package.tarball.as_str()));
                item
            })
            .collect(),
    );
    let root = ctx.source_root.borrow().clone();
    let scanner = scanner.to_owned();
    let input = input.pretty();
    let advisories = tokio::task::spawn_blocking(move || run_scanner(&root, &scanner, &input))
        .await
        .context("security scanner task failed")??;
    let Value::Array(advisories) = advisories else {
        bail!("security scanner must return an array of advisories");
    };
    for advisory in advisories {
        let level = advisory.str("level").unwrap_or("fatal");
        let package = advisory.str("package").unwrap_or("");
        let description = advisory
            .str("description")
            .or_else(|| advisory.str("message"))
            .unwrap_or("");
        let url = advisory.str("url").unwrap_or("");
        match level {
            "fatal" => bail!(
                "security scanner rejected {package}: {description}{}",
                if url.is_empty() {
                    String::new()
                } else {
                    format!(" ({url})")
                }
            ),
            "warn" => crate::util::style::progress::message(format_args!(
                "tnpm: warning: security scanner advisory for {package}: {description}{}",
                if url.is_empty() {
                    String::new()
                } else {
                    format!(" ({url})")
                }
            )),
            other => bail!("security scanner returned unknown advisory level: {other}"),
        }
    }
    Ok(())
}

fn run_scanner(root: &Path, scanner: &str, input: &str) -> Result<Value> {
    let script = r#"
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const spec = process.argv[2];
const input = JSON.parse(readFileSync(0, 'utf8'));
let mod;
if (spec.startsWith('.') || spec.startsWith('/') || /^[A-Za-z]:[\\/]/.test(spec)) {
  mod = await import(pathToFileURL(path.resolve(spec)).href);
} else {
  mod = await import(spec);
}
const scanner = mod.scanner ?? mod.default?.scanner ?? mod.default;
if (!scanner || typeof scanner.scan !== 'function') {
  console.error('security scanner does not export scanner.scan()');
  process.exit(2);
}
const advisories = await scanner.scan({ packages: input });
if (!Array.isArray(advisories)) {
  console.error('security scanner must return an array');
  process.exit(2);
}
process.stdout.write(JSON.stringify(advisories));
"#;
    let temporary = tempfile::Builder::new()
        .prefix(".tnpm-scanner-")
        .suffix(".mjs")
        .tempfile_in(root)
        .context("could not create security scanner bridge")?;
    fs::write(temporary.path(), script)?;
    let mut child = Command::new("node")
        .arg(temporary.path())
        .arg(scanner)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("security scanner requires Node.js 22.6+ on PATH")?;
    child
        .stdin
        .take()
        .context("scanner stdin unavailable")?
        .write_all(input.as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("security scanner failed: {}", stderr.trim());
    }
    let text = String::from_utf8(output.stdout).context("security scanner output is not UTF-8")?;
    let value = Value::parse(&text).context("security scanner returned invalid JSON")?;
    ensure!(
        matches!(value, Value::Array(_)),
        "security scanner must return an array of advisories"
    );
    Ok(value)
}
