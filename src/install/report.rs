//! Successful package changes from before/after trees or lockfiles.
use crate::{
    cli::Options,
    json::Value,
    lockfile::{self, Lockfile},
    util::style::{self, Tone, progress},
};
use std::collections::BTreeSet;

enum ChangeKind {
    Added,
    Updated,
    Removed,
}

impl ChangeKind {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Updated => "updated",
            Self::Removed => "removed",
        }
    }
}

pub(super) fn print(
    options: &Options,
    before: &Lockfile,
    after: &Lockfile,
    direct: &BTreeSet<String>,
) {
    progress::finish();
    let paths: BTreeSet<_> = before
        .packages
        .keys()
        .chain(after.packages.keys())
        .filter(|p| !p.is_empty())
        .collect();
    let mut changes = Vec::new();
    let (mut added, mut updated, mut removed, mut printed) = (0, 0, 0, 0);
    for path in paths {
        let old = before.packages.get(path);
        let new = after.packages.get(path);
        let from = old.and_then(|e| e.str("version"));
        let to = new.and_then(|e| e.str("version"));
        let names = old
            .and_then(|e| e.str("name"))
            .zip(new.and_then(|e| e.str("name")));
        let identity_changed = names.is_some_and(|(a, b)| a != b);
        let kind = match (old, new) {
            (None, Some(_)) => ChangeKind::Added,
            (Some(_), None) => ChangeKind::Removed,
            (Some(_), Some(_)) if from != to || identity_changed => ChangeKind::Updated,
            _ => continue,
        };
        if options.json {
            let mut change = Value::object();
            change.set("name", Value::from(lockfile::name_at(path)));
            change.set("kind", Value::from(kind.as_str()));
            change.set("from", from.map(Value::from).unwrap_or(Value::Null));
            change.set("to", to.map(Value::from).unwrap_or(Value::Null));
            change.set("location", Value::from(path.as_str()));
            changes.push(change);
        } else {
            match kind {
                ChangeKind::Added => added += 1,
                ChangeKind::Removed => removed += 1,
                ChangeKind::Updated => updated += 1,
            }
            if !direct.contains(path)
                && old.and_then(|e| e.get("link")) != Some(&Value::Bool(true))
                && new.and_then(|e| e.get("link")) != Some(&Value::Bool(true))
            {
                continue;
            }
            let name = path.strip_prefix("node_modules/").unwrap_or(path);
            let line = match kind {
                ChangeKind::Added => {
                    to.map_or_else(|| format!("+ {name}"), |to| format!("+ {name}@{to}"))
                }
                ChangeKind::Removed => {
                    from.map_or_else(|| format!("- {name}"), |from| format!("- {name}@{from}"))
                }
                ChangeKind::Updated => {
                    let (from, to) = (from.unwrap_or("?"), to.unwrap_or("?"));
                    if let Some((old, new)) = names.filter(|_| identity_changed) {
                        format!("~ {name} {old}@{from} -> {new}@{to}")
                    } else {
                        format!("~ {name} {from} -> {to}")
                    }
                }
            };
            println!("{}", progress::escape_controls(&line));
            printed += 1;
        }
    }
    if options.json {
        let mut result = Value::object();
        result.set("updated", Value::Number(changes.len().to_string()));
        result.set(
            "mode",
            Value::from(if options.lock_only && options.no_save {
                "planned"
            } else if options.lock_only {
                "lockfile"
            } else {
                "installed"
            }),
        );
        result.set("changes", Value::Array(changes));
        println!("{}", result.pretty());
    } else {
        let summary = if added + updated + removed == 0 {
            if options.command == "update" {
                "No packages were updated.".to_owned()
            } else {
                "No package changes.".to_owned()
            }
        } else {
            if printed > 0 {
                println!();
            }
            let install = if options.lock_only {
                "added"
            } else {
                "installed"
            };
            let counts = [(install, added), ("updated", updated), ("removed", removed)]
                .into_iter()
                .filter(|&(_, count)| count != 0)
                .map(|(verb, count)| {
                    let unit = if count == 1 { "package" } else { "packages" };
                    format!("{verb} {count} {unit}")
                })
                .collect::<Vec<_>>()
                .join(", ");
            if options.lock_only && options.no_save {
                format!("Planned changes (not saved): {counts}")
            } else if options.lock_only {
                format!("Lockfile changes: {counts}")
            } else {
                counts
            }
        };
        println!("{}", style::stdout(&summary, Tone::Success));
    }
}
