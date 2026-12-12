use crate::{config::Config, json::Value};
use anyhow::{Context, Result, bail};
#[cfg(windows)]
use std::fs;
use std::{env, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Node,
    Bun,
}

impl Engine {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "node" => Ok(Self::Node),
            "bun" => Ok(Self::Bun),
            _ => bail!("engine must be node or bun"),
        }
    }

    pub fn select(config: &Config, manifest: Option<&Value>) -> Self {
        if let Some(engine) = config.engine() {
            return engine;
        }
        if let Some(engines) = manifest.and_then(|data| data.get("engines"))
            && engines.str("bun").is_some()
            && engines.str("node").is_none()
        {
            Self::Bun
        } else {
            Self::Node
        }
    }

    pub fn shim(self) -> Result<Option<tempfile::TempDir>> {
        if self == Self::Node {
            return Ok(None);
        }
        let bun = Self::bun_path()?;
        let dir = tempfile::Builder::new().prefix("tnpm-bun-").tempdir()?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(bun, dir.path().join("node"))?;
        #[cfg(windows)]
        {
            let node = dir.path().join("node.exe");
            if fs::hard_link(&bun, &node).is_err() {
                fs::copy(bun, node)?;
            }
        }
        Ok(Some(dir))
    }

    pub fn bun_path() -> Result<PathBuf> {
        let filename = if cfg!(windows) { "bun.exe" } else { "bun" };
        env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .map(|path| path.join(filename))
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
            .context("could not find Bun on PATH (required by the bun engine)")?
            .canonicalize()
            .context("could not resolve Bun executable")
    }
}
