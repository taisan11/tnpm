//! Defaults and new security/integrity/workspace features.
use crate::support::Fixture;
use std::fs;

#[cfg(unix)]
#[test]
fn default_install_uses_isolated_layout_and_shared_file_store() {
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new();
    f.single("app", r#", "dependencies":{"sub":"1"}"#);
    f.single("sub", "");
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    f.ok(&["install", "--ignore-scripts"]);
    assert!(f.root.join("node_modules/.tnpm-layout").is_file());
    assert!(f.root.join("node_modules/app/package.json").is_file());
    assert!(!f.root.join("node_modules/sub").exists());
    assert!(
        f.root
            .join("node_modules/app/node_modules/sub/package.json")
            .is_file()
    );
    let installed = fs::metadata(f.root.join("node_modules/app/index.js")).unwrap();
    assert!(installed.nlink() >= 2);
    assert!(f.root.join("home/.tnpm/cache/files-v1").is_dir());
}

#[test]
fn minimum_release_age_defaults_to_twelve_hours_and_can_be_disabled() {
    let f = Fixture::new();
    let old = f.package("app", "1.0.0", "");
    let new = f.package("app", "2.0.0", "");
    f.registry_timed(
        "app",
        "2.0.0",
        &[("1.0.0", old), ("2.0.0", new)],
        &[("2.0.0", "2999-01-01T00:00:00Z")],
    );
    f.file("package.json", r#"{"dependencies":{"app":">=1"}}"#);
    f.ok(&["install", "--ignore-scripts"]);
    assert!(
        fs::read_to_string(f.root.join("node_modules/app/package.json"))
            .unwrap()
            .contains("1.0.0")
    );
    fs::remove_file(f.root.join("tnpm-lock.json")).unwrap();
    fs::remove_dir_all(f.root.join("node_modules")).unwrap();
    f.file(".npmrc", "minimum-release-age=0\n");
    f.ok(&["install", "--ignore-scripts"]);
    assert!(
        fs::read_to_string(f.root.join("node_modules/app/package.json"))
            .unwrap()
            .contains("2.0.0")
    );
}

#[test]
fn only_too_new_versions_fail_with_a_clear_error() {
    let f = Fixture::new();
    let new = f.package("app", "2.0.0", "");
    f.registry_timed(
        "app",
        "2.0.0",
        &[("2.0.0", new)],
        &[("2.0.0", "2999-01-01T00:00:00Z")],
    );
    f.file("package.json", r#"{"dependencies":{"app":"2"}}"#);
    let out = f.invoke(&["install", "--ignore-scripts"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("minimum-release-age=720"));
}

#[test]
fn osv_malicious_package_check_blocks_install() {
    let f = Fixture::new();
    f.single("evil", "");
    f.file("package.json", r#"{"dependencies":{"evil":"1"}}"#);
    f.routes.lock().unwrap().insert(
        "/osv".into(),
        br#"{"results":[{"vulns":[{"id":"MAL-2026-1","summary":"known malware"}]}]}"#.to_vec(),
    );
    f.file(
        ".npmrc",
        &format!(
            "minimum-release-age=0\nadvisory-url={}osv\nadvisory-check=on\n",
            f.url
        ),
    );
    let out = f.invoke(&["install", "--ignore-scripts"]);
    assert!(!out.status.success());
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("ERR_MALICIOUS_PACKAGE"), "{error}");
    assert!(error.contains("MAL-2026-1"), "{error}");
}

#[test]
fn clean_osv_response_allows_install() {
    let f = Fixture::new();
    f.single("safe", "");
    f.file("package.json", r#"{"dependencies":{"safe":"1"}}"#);
    f.routes
        .lock()
        .unwrap()
        .insert("/osv".into(), br#"{"results":[{}]}"#.to_vec());
    f.file(
        ".npmrc",
        &format!(
            "minimum-release-age=0\nadvisory-url={}osv\nadvisory-check=on\n",
            f.url
        ),
    );
    f.ok(&["install", "--ignore-scripts"]);
    assert!(f.root.join("node_modules/safe/package.json").is_file());
}

#[test]
fn bun_compatible_security_scanner_blocks_fatal_advisories() {
    let f = Fixture::new();
    f.single("evil", "");
    f.file("package.json", r#"{"dependencies":{"evil":"1"}}"#);
    f.file(
        "node_modules/acme-scanner/package.json",
        r#"{"name":"acme-scanner","version":"1.0.0","type":"module","exports":"./index.mjs"}"#,
    );
    f.file(
        "node_modules/acme-scanner/index.mjs",
        r#"export const scanner = {
  version: "1",
  async scan({ packages }) {
    return packages
      .filter((pkg) => pkg.name === "evil")
      .map((pkg) => ({ level: "fatal", package: pkg.name, description: "blocked by test scanner" }));
  },
};"#,
    );
    f.file(
        ".npmrc",
        "minimum-release-age=0\nadvisory-check=off\nsecurity-scanner=acme-scanner\n",
    );
    let out = f.invoke(&["install", "--ignore-scripts"]);
    assert!(!out.status.success());
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("security scanner rejected evil"), "{error}");
}

#[cfg(target_os = "macos")]
#[test]
fn build_sandbox_restricts_dependency_writes_and_network() {
    let f = Fixture::new();
    f.single(
        "sandboxed",
        r#", "scripts":{"install":"echo inside > inside.txt; (echo outside > ../outside.txt) 2>/dev/null || echo blocked > write-blocked.txt; node -e \"require('net').connect(80,'127.0.0.1').on('connect',()=>{require('fs').writeFileSync('network-allowed','yes');process.exit(0)}).on('error',()=>{require('fs').writeFileSync('network-blocked','yes')});setTimeout(()=>process.exit(0),500)\""}"#,
    );
    f.file(
        "package.json",
        r#"{"dependencies":{"sandboxed":"1"},"trustedDependencies":["sandboxed"]}"#,
    );
    let out = f.invoke(&["install", "--build-sandbox"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let package = f.root.join("node_modules/sandboxed");
    assert!(package.join("inside.txt").is_file());
    assert!(package.join("write-blocked.txt").is_file());
    assert!(!f.root.join("node_modules/outside.txt").exists());
    assert!(package.join("network-blocked").is_file());
    assert!(!package.join("network-allowed").exists());
}

#[test]
fn verify_detects_tampered_installed_files_and_store_objects() {
    let f = Fixture::new();
    f.single("app", "");
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    f.ok(&["install", "--ignore-scripts"]);
    f.ok(&["verify"]);
    let json = f.ok(&["verify", "--json"]);
    assert!(json.contains("\"ok\": true"), "{json}");

    // Replace the installed file with different content without touching the store.
    let installed = f.root.join("node_modules/app/index.js");
    fs::remove_file(&installed).unwrap();
    fs::write(&installed, "tampered\n").unwrap();
    let out = f.invoke(&["verify"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("installed files changed"));

    // Reinstall to restore, then corrupt a shared store object.
    f.ok(&["install", "--ignore-scripts", "--offline"]);
    f.ok(&["verify"]);
    let object = fs::read_dir(f.root.join("home/.tnpm/cache/files-v1"))
        .unwrap()
        .flat_map(|dir| fs::read_dir(dir.unwrap().path()).unwrap())
        .map(|entry| entry.unwrap().path())
        .next()
        .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&object, fs::Permissions::from_mode(0o644)).unwrap();
    }
    fs::write(&object, b"corrupted\n").unwrap();
    let out = f.invoke(&["verify"]);
    assert!(!out.status.success());
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("store object"), "{error}");
}

#[test]
fn pnpm_workspace_yaml_and_filter_selectors_work() {
    let f = Fixture::new();
    f.file("package.json", r#"{"private":true}"#);
    f.file("pnpm-workspace.yaml", "packages:\n  - 'packages/*'\n");
    f.file(
        "packages/a/package.json",
        r#"{"name":"a","version":"1.0.0","dependencies":{"b":"workspace:*"},"scripts":{"mark":"echo a > ran"}}"#,
    );
    f.file(
        "packages/b/package.json",
        r#"{"name":"b","version":"1.0.0","scripts":{"mark":"echo b > ran"}}"#,
    );
    f.file(
        "packages/c/package.json",
        r#"{"name":"c","version":"1.0.0","scripts":{"mark":"echo c > ran"}}"#,
    );
    f.ok(&["install", "--ignore-scripts"]);
    f.ok(&["run", "-r", "--filter", "...a", "mark"]);
    assert!(f.root.join("packages/a/ran").is_file());
    assert!(f.root.join("packages/b/ran").is_file());
    assert!(!f.root.join("packages/c/ran").exists());
    for name in ["a", "b"] {
        fs::remove_file(f.root.join(format!("packages/{name}/ran"))).unwrap();
    }
    f.ok(&["run", "-r", "--filter", "b...", "--filter", "!c", "mark"]);
    assert!(f.root.join("packages/a/ran").is_file());
    assert!(f.root.join("packages/b/ran").is_file());
    assert!(!f.root.join("packages/c/ran").exists());
}

#[test]
fn isolated_rebuild_and_prune_update_links_and_fingerprints() {
    let f = Fixture::new();
    f.single("app", r#", "scripts":{"install":"echo built > built.txt"}"#);
    f.file(
        "package.json",
        r#"{"dependencies":{"app":"1"},"trustedDependencies":["app"]}"#,
    );
    f.ok(&["install", "--ignore-scripts"]);
    f.ok(&["verify"]);
    f.ok(&["rebuild", "app", "--offline"]);
    assert!(f.root.join("node_modules/app/built.txt").is_file());
    f.ok(&["verify"]);
    f.file(
        "node_modules/junk/package.json",
        r#"{"name":"junk","version":"1.0.0"}"#,
    );
    f.ok(&["prune"]);
    assert!(!f.root.join("node_modules/junk").exists());
    assert!(f.root.join("node_modules/app/package.json").is_file());
    f.ok(&["verify"]);
}
