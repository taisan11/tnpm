use crate::{cli::Options, engine::Engine, json::Value};
use anyhow::{Context, Result, bail};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    path::{Path, PathBuf},
};

mod credentials;
mod http;

static PATH_KEYS: phf::Set<&'static str> = phf::phf_set! {
    "cache", "prefix", "userconfig", "globalconfig", "store-dir", "cafile", "certfile", "keyfile",
};

static PROTECTED_FIELDS: phf::Set<&'static str> = phf::phf_set! {
    "username", "keyfile", "cert", "key",
};

pub fn project_root(start: &Path) -> PathBuf {
    let start = if start.is_absolute() {
        start.to_owned()
    } else {
        env::current_dir().unwrap_or_default().join(start)
    };
    start
        .ancestors()
        .find(|path| path.join("package.json").is_file())
        .unwrap_or(&start)
        .to_owned()
}

pub struct Config {
    values: BTreeMap<String, String>,
    arrays: BTreeMap<String, Vec<String>>,
}

impl Config {
    pub fn load(root: &Path, options: &Options) -> Result<Self> {
        let home = env::var("HOME")
            .or_else(|_| env::var("USERPROFILE"))
            .ok()
            .filter(|home| !home.is_empty())
            .or_else(|| dirs::home_dir().map(|home| home.to_string_lossy().into_owned()))
            .unwrap_or_default();
        // Non-Unicode environment entries are skipped rather than aborting the
        // process: only ASCII `npm_config_*` keys are meaningful to tnpm.
        let env_values: BTreeMap<_, _> = env::vars_os()
            .filter_map(|(key, value)| {
                let key = key.into_string().ok()?;
                key.get(..11)?
                    .eq_ignore_ascii_case("npm_config_")
                    .then(|| (env_key(&key[11..]), value.to_string_lossy().into_owned()))
            })
            .collect();
        let mut prefix = options
            .prefix
            .as_ref()
            .map(|path| path.display().to_string())
            .or_else(|| env_values.get("prefix").cloned())
            .unwrap_or_else(|| {
                if options.global {
                    default_global_prefix(&home)
                } else {
                    "/usr/local".into()
                }
            });
        let userconfig = expand_path(
            &options
                .userconfig
                .clone()
                .or_else(|| env_values.get("userconfig").cloned())
                .unwrap_or_else(|| format!("{home}/.npmrc")),
            &home,
        );
        // User configuration can select the prefix/global config file too.
        let mut user = Self {
            values: BTreeMap::new(),
            arrays: BTreeMap::new(),
        };
        user.read_npmrc(&PathBuf::from(&userconfig), &home)?;
        if options.prefix.is_none()
            && !env_values.contains_key("prefix")
            && let Some(value) = user.get("prefix")
        {
            prefix = value.to_owned();
        }
        let globalconfig = expand_path(
            &options
                .globalconfig
                .clone()
                .or_else(|| env_values.get("globalconfig").cloned())
                .or_else(|| user.get("globalconfig").map(str::to_owned))
                .unwrap_or_else(|| format!("{prefix}/etc/npmrc")),
            &home,
        );
        let mut config = Self {
            values: BTreeMap::from([
                ("registry".into(), "https://registry.npmjs.org/".into()),
                ("@jsr:registry".into(), "https://npm.jsr.io/".into()),
                ("tag".into(), "latest".into()),
                ("prefix".into(), prefix),
                ("cache".into(), format!("{home}/.npm")),
                ("store-dir".into(), format!("{home}/.tnpm/cache")),
                ("node-linker".into(), "isolated".into()),
                ("package-import-method".into(), "auto".into()),
                ("toolchain-tsrs".into(), "auto".into()),
                ("userconfig".into(), userconfig.clone()),
                ("globalconfig".into(), globalconfig.clone()),
                ("git-tag-version".into(), "true".into()),
                ("tag-version-prefix".into(), "v".into()),
                ("ignore-scripts".into(), "false".into()),
                ("allow-same-version".into(), "false".into()),
                ("preid".into(), String::new()),
                ("save-prefix".into(), "^".into()),
                ("save-exact".into(), "false".into()),
                ("audit".into(), "true".into()),
                ("fund".into(), "true".into()),
                ("progress".into(), "true".into()),
                ("minimum-release-age".into(), "720".into()),
                ("advisory-check".into(), "on".into()),
                (
                    "advisory-url".into(),
                    "https://api.osv.dev/v1/querybatch".into(),
                ),
                ("security-scanner".into(), String::new()),
                ("build-sandbox".into(), "false".into()),
                ("loglevel".into(), "notice".into()),
            ]),
            arrays: BTreeMap::new(),
        };
        for path in [
            PathBuf::from(globalconfig),
            PathBuf::from(userconfig),
            root.join(".npmrc"),
        ] {
            config.read_npmrc(&path, &home)?;
        }
        for (key, value) in env_values {
            let value = if path_key(&key) {
                expand_path(&value, &home)
            } else {
                value
            };
            config.set(key, value);
        }
        for (key, value) in &options.config {
            let value = if path_key(key) {
                expand_path(value, &home)
            } else {
                value.clone()
            };
            config.set(key.clone(), value);
        }
        if let Some(path) = &options.prefix {
            config.set("prefix".into(), path.display().to_string());
        }
        if let Some(tag) = &options.tag {
            config.set("tag".into(), tag.clone());
        }
        if let Some(level) = &options.loglevel {
            config.set("loglevel".into(), level.clone());
        }
        if let Some(color) = options.color {
            config.set("color".into(), color.to_string());
        }
        if let Some(omit) = &options.omit {
            config.set("omit".into(), omit.clone());
        }
        if let Some(include) = &options.include {
            config.set("include".into(), include.clone());
        }
        if let Some(path) = &options.userconfig {
            config.set("userconfig".into(), expand_path(path, &home));
        }
        if let Some(path) = &options.globalconfig {
            config.set("globalconfig".into(), expand_path(path, &home));
        }
        if let Some(linker) = &options.node_linker {
            config.set("node-linker".into(), linker.clone());
        }
        if let Some(engine) = options.engine {
            let name = match engine {
                Engine::Node => "node",
                Engine::Bun => "bun",
            };
            config.set("engine".into(), name.into());
        }
        if let Some(engine) = config.get("engine") {
            Engine::parse(engine)?;
        }
        if let Some(store_dir) = &options.store_dir {
            config.set("store-dir".into(), store_dir.display().to_string());
        }
        if let Some(method) = &options.package_import_method {
            config.set("package-import-method".into(), method.clone());
        }
        match config.get("package-import-method") {
            Some("auto" | "hardlink" | "copy" | "clone-or-copy") => {}
            _ => bail!("package-import-method must be auto, hardlink, copy or clone-or-copy"),
        }
        match config.get("node-linker") {
            Some("hoisted" | "isolated") => {}
            _ => bail!("node-linker must be hoisted or isolated"),
        }
        if !config
            .get("minimum-release-age")
            .is_some_and(|value| value.parse::<u64>().is_ok())
        {
            bail!("minimum-release-age must be a non-negative number of minutes");
        }
        let advisory = config.get("advisory-check").unwrap_or("on").to_owned();
        let advisory = match advisory.as_str() {
            "true" => "on",
            "false" => "off",
            other => other,
        };
        if !matches!(advisory, "off" | "on" | "required") {
            bail!("advisory-check must be off, on or required");
        }
        if advisory != config.get("advisory-check").unwrap_or("") {
            config.set("advisory-check".into(), advisory.into());
        }
        if let Some(url) = config.get("advisory-url").filter(|value| !value.is_empty()) {
            let url = reqwest::Url::parse(url).context("invalid advisory-url")?;
            if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
                bail!("advisory-url must be an HTTP(S) URL");
            }
        }
        if let Some(value) = config.get("build-sandbox").map(str::to_owned) {
            let normalized = match value.as_str() {
                "on" | "true" => Some("true"),
                "off" | "false" => Some("false"),
                _ => None,
            };
            let Some(normalized) = normalized else {
                bail!("build-sandbox must be true or false");
            };
            if normalized != value {
                config.set("build-sandbox".into(), normalized.into());
            }
        }
        if config
            .get("security-scanner")
            .is_some_and(|value| value.chars().any(char::is_control))
        {
            bail!("security-scanner must not contain control characters");
        }
        if !config
            .get("store-dir")
            .is_some_and(|value| Path::new(value).is_absolute())
        {
            bail!("store-dir must be an absolute path");
        }
        if !matches!(
            config.get("toolchain-tsrs"),
            Some("auto" | "on" | "off" | "true" | "false")
        ) {
            bail!("toolchain-tsrs must be auto, on, or off");
        }
        if let Some(registry) = &options.registry {
            config.set("registry".into(), registry.clone());
        }
        for key in [
            "_auth",
            "_authToken",
            "username",
            "_password",
            "certfile",
            "keyfile",
        ] {
            if config.get(key).is_some_and(|v| !v.is_empty()) {
                bail!("{key} must be scoped to a registry in .npmrc (//host/path/:{key})");
            }
        }
        Ok(config)
    }

    fn set(&mut self, key: String, value: String) {
        self.arrays.remove(&key);
        self.values.insert(key, value);
    }

    fn read_npmrc(&mut self, path: &Path, home: &str) -> Result<()> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e).with_context(|| format!("could not read {}", path.display())),
        };
        let mut array_keys = BTreeSet::new();
        // The first `key[]` in each file replaces the array from earlier files.
        let mut arrays = BTreeSet::new();
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with(['#', ';']) {
                continue;
            }
            let (key, value) = line.split_once('=').unwrap_or((line, "true"));
            let key = key.trim();
            // npm consumes flat ini keys; section headers have no config meaning.
            if key.is_empty() || (key.starts_with('[') && key.ends_with(']')) {
                continue;
            }
            let value = expand_env(&ini_value(value));
            let value = if path_key(key.trim_end_matches("[]")) {
                expand_path(&value, home)
            } else {
                value
            };
            if let Some(key) = key.strip_suffix("[]") {
                if arrays.insert(key.to_owned()) {
                    self.arrays.insert(key.to_owned(), Vec::new());
                }
                array_keys.insert(key.to_owned());
                self.arrays.entry(key.to_owned()).or_default().push(value);
            } else {
                self.set(key.into(), value);
                arrays.remove(key);
            }
        }
        // Join repeated `key[]` entries once instead of rebuilding the string
        // for every line, which is quadratic for large configurations.
        for key in array_keys {
            let joined = self
                .arrays
                .get(&key)
                .filter(|items| !items.is_empty())
                .map(|items| items.join(","));
            // No array means a later non-array assignment already replaced the key.
            if let Some(joined) = joined {
                self.values.insert(key, joined);
            }
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn engine(&self) -> Option<Engine> {
        self.get("engine")
            .map(|value| Engine::parse(value).expect("validated engine"))
    }

    pub fn enabled(&self, key: &str) -> bool {
        self.get(key) == Some("true")
    }

    pub fn print(&self, keys: &[String], json: bool) -> Result<()> {
        for key in keys {
            if protected(key) {
                bail!("{key} is protected and cannot be retrieved");
            }
        }
        if json || keys.is_empty() {
            let mut result = Value::object();
            for (key, value) in &self.values {
                if !protected(key) && (keys.is_empty() || keys.contains(key)) {
                    result.set(
                        key,
                        if let Some(items) = self.arrays.get(key) {
                            Value::Array(items.iter().map(|s| Value::from(s.as_str())).collect())
                        } else {
                            match value.as_str() {
                                "true" => Value::Bool(true),
                                "false" => Value::Bool(false),
                                _ => Value::from(value.as_str()),
                            }
                        },
                    );
                }
            }
            if json && keys.len() == 1 {
                println!("{}", result.get(&keys[0]).unwrap_or(&Value::Null).pretty());
            } else if json {
                println!("{}", result.pretty());
            } else {
                for (key, value) in result.members() {
                    println!("{key}={}", value.display());
                }
            }
        } else {
            for key in keys {
                println!("{}", self.get(key).unwrap_or("undefined"));
            }
        }
        Ok(())
    }
}

fn default_global_prefix(home: &str) -> String {
    #[cfg(windows)]
    {
        let local = env::var("LOCALAPPDATA")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| {
                Path::new(home)
                    .join("AppData/Local")
                    .to_string_lossy()
                    .into_owned()
            });
        Path::new(&local)
            .join("Programs/tnpm")
            .to_string_lossy()
            .into_owned()
    }
    #[cfg(not(windows))]
    {
        format!("{home}/.local")
    }
}

fn protected(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    key.contains("auth")
        || key.contains("password")
        || key.contains("token")
        || PROTECTED_FIELDS.contains(key.rsplit(':').next().unwrap_or(&key))
}

fn expand_env(value: &str) -> String {
    let mut result = String::new();
    let mut rest = value;
    while let Some(start) = rest.find("${") {
        result.push_str(&rest[..start]);
        let Some(end) = rest[start + 2..].find('}') else {
            result.push_str(&rest[start..]);
            return result;
        };
        let name = &rest[start + 2..start + 2 + end];
        let (name, empty) = name
            .strip_suffix('?')
            .map(|n| (n, true))
            .unwrap_or((name, false));
        result.push_str(&env::var(name).unwrap_or_else(|_| {
            if empty {
                String::new()
            } else {
                format!("${{{name}}}")
            }
        }));
        rest = &rest[start + 3 + end..];
    }
    result.push_str(rest);
    result
}

fn env_key(key: &str) -> String {
    let lower = key.to_ascii_lowercase();
    if lower == "_authtoken" {
        "_authToken".into()
    } else if key.starts_with('_') {
        lower
    } else if key.starts_with(['/', '@']) {
        key.into()
    } else {
        lower.replace('_', "-")
    }
}

fn path_key(key: &str) -> bool {
    PATH_KEYS.contains(key.rsplit(':').next().unwrap_or(key))
}

fn expand_path(value: &str, home: &str) -> String {
    value
        .strip_prefix("~/")
        .map(|rest| format!("{home}/{rest}"))
        .unwrap_or_else(|| value.into())
}

fn ini_value(value: &str) -> String {
    let value = value.trim();
    if let Some(quote @ ('\'' | '"')) = value.chars().next() {
        let mut escaped = false;
        for (index, c) in value.char_indices().skip(1) {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' && quote == '"' {
                escaped = true;
                continue;
            }
            if c == quote {
                let tail = value[index + 1..].trim_start();
                if tail.is_empty() || tail.starts_with(['#', ';']) {
                    if quote == '"'
                        && let Ok(decoded) = Value::parse(&value[..=index])
                        && let Some(decoded) = decoded.string()
                    {
                        return decoded.into();
                    }
                    return value[1..index].into();
                }
                break;
            }
        }
    }
    let mut result = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, ';' | '#') {
            break;
        }
        if c == '\\' && chars.peek().is_some_and(|c| matches!(c, ';' | '#' | '\\')) {
            result.push(chars.next().unwrap());
        } else {
            result.push(c);
        }
    }
    result.trim().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protects_registry_tokens() {
        assert!(protected("//registry.npmjs.org/:_authToken"));
        assert!(protected("_password"));
        assert!(protected("//registry.test/:username"));
        assert!(protected("//registry.test/:keyfile"));
        assert!(!protected("registry"));
    }

    #[test]
    fn fixed_keys_match_only_whole_fields_and_preserve_scoped_behavior() {
        for key in [
            "cache",
            "prefix",
            "userconfig",
            "globalconfig",
            "cafile",
            "certfile",
            "keyfile",
        ] {
            assert!(path_key(key));
            assert!(path_key(&format!("//registry.test:8443/team/:{key}")));
        }
        for key in [
            "registry",
            "node-options",
            "cache-extra",
            "mykeyfile",
            "KEYFILE",
        ] {
            assert!(!path_key(key), "{key}");
        }
        for key in ["username", "keyfile", "cert", "key"] {
            assert!(protected(key));
            assert!(protected(&format!("//registry.test:8443/team/:{key}")));
        }
        assert!(protected("custom-auth-token"));
        assert!(!protected("monkeyfile"));
        assert!(!protected("certfile"));
    }

    #[test]
    fn environment_names_preserve_auth_keys_and_normalize_options() {
        assert_eq!(env_key("STRICT_PEER_DEPS"), "strict-peer-deps");
        assert_eq!(env_key("_AUTHTOKEN"), "_authToken");
        assert_eq!(env_key("_PASSWORD"), "_password");
        assert_eq!(
            env_key("//registry.test/Team/:_authToken"),
            "//registry.test/Team/:_authToken"
        );
    }

    #[test]
    fn ini_values_preserve_quoted_comments_and_unescape_plain_values() {
        assert_eq!(ini_value("'a#b;c' ; comment"), "a#b;c");
        assert_eq!(ini_value(r##""a\"#b;c" # comment"##), "a\"#b;c");
        assert_eq!(ini_value(r"a\#b\;c # comment"), "a#b;c");
        assert_eq!(ini_value("  value ; comment"), "value");
    }
}
