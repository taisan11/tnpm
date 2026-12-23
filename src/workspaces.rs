//! Workspace discovery without following directory symlinks or entering node_modules.
use crate::{json::Value, lockfile, manifest, semver};
use anyhow::{Context, Result, bail};
use glob::{MatchOptions, Pattern};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Workspace {
    pub name: String,
    pub relative: String,
    pub manifest: Value,
}

struct WorkspacePattern {
    include: bool,
    matcher: Pattern,
    // Avoid walking unrelated subtrees for simple literal prefixes.
    literal_prefix: String,
}

fn matches(pattern: &WorkspacePattern, path: &str) -> bool {
    pattern.matcher.matches_path_with(
        Path::new(path),
        MatchOptions {
            case_sensitive: true,
            require_literal_separator: true,
            require_literal_leading_dot: true,
        },
    )
}

fn may_contain_match(pattern: &WorkspacePattern, dir: &str) -> bool {
    let prefix = &pattern.literal_prefix;
    prefix.is_empty()
        || dir == prefix
        || dir.starts_with(&format!("{prefix}/"))
        || prefix.starts_with(&format!("{dir}/"))
}

fn yaml_scalar(raw: &str) -> String {
    let raw = raw.trim();
    if let Some(quote @ ('\'' | '"')) = raw.chars().next()
        && let Some(end) = raw[1..].find(quote)
    {
        return raw[1..1 + end].to_owned();
    }
    raw.split(" #").next().unwrap_or(raw).trim().to_owned()
}

fn yaml_workspace_patterns(root: &Path) -> Result<Option<Vec<String>>> {
    for name in ["pnpm-workspace.yaml", "tnpm-workspace.yaml"] {
        let path = root.join(name);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(error).with_context(|| format!("could not read {}", path.display()));
            }
        };
        let mut patterns = Vec::new();
        let mut in_packages = false;
        for raw in text.lines() {
            let line = raw.trim_end();
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let indent = line.len() - line.trim_start().len();
            if indent == 0 {
                if let Some(rest) = line.strip_prefix("packages:") {
                    in_packages = true;
                    let rest = rest.trim();
                    if rest.starts_with('[') && rest.ends_with(']') {
                        for item in rest[1..rest.len() - 1].split(',') {
                            let item = yaml_scalar(item);
                            if !item.is_empty() {
                                patterns.push(item);
                            }
                        }
                        in_packages = false;
                    }
                } else {
                    in_packages = false;
                }
                continue;
            }
            if in_packages && let Some(item) = trimmed.strip_prefix('-') {
                let item = yaml_scalar(item);
                if !item.is_empty() {
                    patterns.push(item);
                }
            }
        }
        return Ok(Some(patterns));
    }
    Ok(None)
}

pub fn patterns(root: &Path, data: &Value) -> Result<Option<Vec<String>>> {
    if let Some(patterns) = yaml_workspace_patterns(root)? {
        return Ok(Some(patterns));
    }
    let Some(patterns) = data.get("workspaces") else {
        return Ok(None);
    };
    let patterns = patterns.get("packages").unwrap_or(patterns);
    let Value::Array(patterns) = patterns else {
        bail!("workspaces must be an array of patterns");
    };
    let mut raw = Vec::with_capacity(patterns.len());
    for pattern in patterns {
        raw.push(
            pattern
                .string()
                .context("workspace pattern must be a string")?
                .to_owned(),
        );
    }
    Ok(Some(raw))
}

fn parse_patterns(raw: &[String]) -> Result<Vec<WorkspacePattern>> {
    raw.iter()
        .map(|raw| {
            let raw = raw.as_str();
            let (include, raw) = raw.strip_prefix('!').map_or((true, raw), |p| (false, p));
            let raw = raw.strip_prefix("./").unwrap_or(raw).trim_end_matches('/');
            if raw.is_empty()
                || raw.starts_with('/')
                || raw.contains(['\\', ':', '{', '}', '\0'])
                || raw.split('/').any(|s| s == ".." || s.is_empty())
            {
                bail!("unsafe or unsupported workspace pattern: {raw}");
            }
            let literal_prefix = raw
                .split('/')
                .take_while(|part| !part.contains(['*', '?', '[', ']']))
                .collect::<Vec<_>>()
                .join("/");
            Ok(WorkspacePattern {
                include,
                matcher: Pattern::new(raw)
                    .with_context(|| format!("invalid workspace glob: {raw}"))?,
                literal_prefix,
            })
        })
        .collect()
}

pub fn discover(root: &Path, data: &Value) -> Result<Vec<Workspace>> {
    let Some(raw) = patterns(root, data)? else {
        return Ok(Vec::new());
    };
    let patterns = parse_patterns(&raw)?;
    fn walk(
        root: &Path,
        relative: &str,
        patterns: &[WorkspacePattern],
        out: &mut Vec<String>,
        depth: usize,
    ) -> Result<()> {
        if depth > 64 {
            bail!("workspace nesting exceeds 64 levels");
        }
        let mut dirs = fs::read_dir(root.join(relative))?.collect::<std::io::Result<Vec<_>>>()?;
        dirs.sort_by_key(|e| e.file_name());
        for entry in dirs {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name == "node_modules" || !entry.file_type()?.is_dir() {
                continue;
            }
            let path = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            if entry.path().join("package.json").is_file()
                && patterns.iter().any(|p| p.include && matches(p, &path))
                && !patterns.iter().any(|p| !p.include && matches(p, &path))
            {
                out.push(path.clone());
            }
            // Traverse using literal prefixes, but let glob handle actual matching.
            if patterns
                .iter()
                .any(|p| p.include && may_contain_match(p, &path))
            {
                walk(root, &path, patterns, out, depth + 1)?;
            }
        }
        Ok(())
    }
    let mut paths = Vec::new();
    if !patterns.is_empty() {
        walk(root, "", &patterns, &mut paths, 0)?;
    }
    let mut names = BTreeSet::new();
    paths
        .into_iter()
        .map(|relative| {
            let manifest =
                manifest::read(&root.join(&relative))?.context("workspace package.json missing")?;
            let name = manifest
                .str("name")
                .context("workspace requires a name")?
                .to_owned();
            if !lockfile::valid_name(&name) || !names.insert(name.clone()) {
                bail!("invalid or duplicate workspace name: {name}");
            }
            let version = manifest.str("version").unwrap_or("0.0.0");
            if semver::Version::parse(version).is_none() {
                bail!("invalid workspace version: {name}@{version}");
            }
            Ok(Workspace {
                name,
                relative,
                manifest,
            })
        })
        .collect()
}

pub fn root(start: &Path) -> Result<Option<PathBuf>> {
    for candidate in start.ancestors() {
        let data = manifest::read(candidate)?.unwrap_or_else(Value::object);
        let Some(raw) = patterns(candidate, &data)? else {
            continue;
        };
        let patterns = parse_patterns(&raw)?;
        let Ok(relative) = start.strip_prefix(candidate) else {
            continue;
        };
        let relative = relative.to_string_lossy().replace('\\', "/");
        if relative.is_empty() {
            continue;
        }
        // Match ancestors of the current directory against the patterns instead
        // of walking the whole repository to discover every workspace.
        let mut prefix = String::new();
        let mut included = false;
        for part in relative.split('/') {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            if patterns.iter().any(|p| !p.include && matches(p, &prefix)) {
                included = false;
            } else if patterns.iter().any(|p| p.include && matches(p, &prefix)) {
                included = true;
            }
        }
        if included {
            return Ok(Some(candidate.to_owned()));
        }
    }
    Ok(None)
}

pub fn selected<'a>(items: &'a [Workspace], selectors: &[String]) -> Result<Vec<&'a Workspace>> {
    if selectors.is_empty() {
        return Ok(items.iter().collect());
    }
    let mut output = Vec::new();
    for selector in selectors {
        let selector = selector.trim_start_matches("./").trim_end_matches('/');
        let found = items
            .iter()
            .filter(|w| {
                w.name == selector
                    || w.relative == selector
                    || w.relative.starts_with(&format!("{selector}/"))
            })
            .collect::<Vec<_>>();
        if found.is_empty() {
            bail!("workspace not found: {selector}");
        }
        for item in found {
            if !output.iter().any(|w: &&Workspace| w.name == item.name) {
                output.push(item);
            }
        }
    }
    Ok(output)
}

fn workspace_edges(items: &[Workspace]) -> Vec<(usize, usize)> {
    let mut edges = Vec::new();
    for (i, item) in items.iter().enumerate() {
        for dep in lockfile::dependencies(&item.manifest, true)
            .into_iter()
            .filter(|dep| !dep.peer)
        {
            let Some((j, other)) = items.iter().enumerate().find(|(_, w)| w.name == dep.name)
            else {
                continue;
            };
            let range = dep.spec.strip_prefix("workspace:").unwrap_or(&dep.spec);
            let matches = dep.spec.starts_with("workspace:")
                || semver::satisfies(other.manifest.str("version").unwrap_or("0.0.0"), range)
                    == Some(true);
            if matches {
                edges.push((i, j));
            }
        }
    }
    edges
}

fn base_matches(item: &Workspace, selector: &str) -> bool {
    let selector = selector
        .strip_prefix("./")
        .unwrap_or(selector)
        .trim_end_matches('/');
    if selector.is_empty() {
        return false;
    }
    if selector.contains(['*', '?', '[', ']']) {
        let Ok(pattern) = Pattern::new(selector) else {
            return false;
        };
        pattern.matches(&item.name)
            || pattern.matches_with(
                &item.relative,
                MatchOptions {
                    case_sensitive: true,
                    require_literal_separator: true,
                    require_literal_leading_dot: true,
                },
            )
    } else {
        item.name == selector
            || item.relative == selector
            || item.relative.starts_with(&format!("{selector}/"))
    }
}

pub fn select_filtered<'a>(
    items: &'a [Workspace],
    filters: &[String],
) -> Result<Vec<&'a Workspace>> {
    if filters.is_empty() {
        return Ok(items.iter().collect());
    }
    let edges = workspace_edges(items);
    let expand = |selector: &str| -> Result<Vec<usize>> {
        let selector = selector.trim();
        if selector.is_empty() {
            bail!("empty workspace filter");
        }
        let (suffix, prefix) = (
            selector.len() > 3 && selector.ends_with("..."),
            selector.len() > 3 && selector.starts_with("..."),
        );
        let base = if suffix {
            &selector[..selector.len() - 3]
        } else if prefix {
            &selector[3..]
        } else {
            selector
        };
        let mut set: BTreeSet<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, item)| base_matches(item, base))
            .map(|(i, _)| i)
            .collect();
        if set.is_empty() {
            bail!("workspace filter matched no packages: {selector}");
        }
        if suffix || prefix {
            let mut queue: Vec<usize> = set.iter().copied().collect();
            while let Some(current) = queue.pop() {
                for &(from, to) in &edges {
                    let next = if suffix {
                        (to == current).then_some(from)
                    } else {
                        (from == current).then_some(to)
                    };
                    if let Some(next) = next
                        && set.insert(next)
                    {
                        queue.push(next);
                    }
                }
            }
        }
        Ok(set.into_iter().collect())
    };
    let mut selected: BTreeSet<usize> = BTreeSet::new();
    let mut any_positive = false;
    let mut positives = Vec::new();
    let mut negatives = Vec::new();
    for filter in filters {
        let (negated, selector) = filter
            .strip_prefix('!')
            .map_or((false, filter.as_str()), |rest| (true, rest));
        if negated {
            negatives.push(selector.to_owned());
        } else {
            any_positive = true;
            positives.push(selector.to_owned());
        }
    }
    if !any_positive {
        selected.extend(0..items.len());
    }
    for selector in positives {
        selected.extend(expand(&selector)?);
    }
    for selector in negatives {
        for index in expand(&selector)? {
            selected.remove(&index);
        }
    }
    Ok(selected.into_iter().map(|i| &items[i]).collect())
}

pub fn select<'a>(
    items: &'a [Workspace],
    selectors: &[String],
    filters: &[String],
) -> Result<Vec<&'a Workspace>> {
    if filters.is_empty() {
        return selected(items, selectors);
    }
    let filtered = select_filtered(items, filters)?;
    if selectors.is_empty() {
        return Ok(filtered);
    }
    let explicit = selected(items, selectors)?;
    Ok(filtered
        .into_iter()
        .filter(|item| explicit.iter().any(|other| other.name == item.name))
        .collect())
}
