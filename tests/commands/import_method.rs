use crate::support::Fixture;
use std::fs;

#[cfg(unix)]
#[test]
fn workspace_symlink_bins_keep_their_links_during_install_and_rebuild() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let f = Fixture::new();
    f.hoisted();
    f.file(
        "package.json",
        r#"{"workspaces":["packages/*"],"dependencies":{"app":"workspace:*"}}"#,
    );
    f.file(
        "packages/app/package.json",
        r#"{"name":"app","version":"1.0.0","bin":{"app":"bin/cli.sh"}}"#,
    );
    f.file(
        "packages/app/lib/cli.sh",
        "#!/bin/sh\nprintf 'workspace\\n'\n",
    );
    fs::create_dir_all(f.root.join("packages/app/bin")).unwrap();
    symlink("../lib/cli.sh", f.root.join("packages/app/bin/cli.sh")).unwrap();
    for command in ["install", "rebuild"] {
        fs::set_permissions(
            f.root.join("packages/app/lib/cli.sh"),
            fs::Permissions::from_mode(0o644),
        )
        .unwrap();
        f.ok(&[
            command,
            "--ignore-scripts",
            "--package-import-method=hardlink",
        ]);
        assert!(
            fs::symlink_metadata(f.root.join("packages/app/bin/cli.sh"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        let output = std::process::Command::new(f.root.join("node_modules/.bin/app"))
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "workspace\n");
    }
}

#[test]
fn import_method_configuration_and_empty_graphs() {
    let f = Fixture::new();
    f.file("package.json", "{}");
    assert_eq!(f.ok(&["get", "package-import-method"]).trim(), "auto");
    for method in ["auto", "hardlink", "copy", "clone-or-copy"] {
        f.file(".npmrc", &format!("package-import-method={method}\n"));
        f.hoisted();
        assert_eq!(f.ok(&["get", "package-import-method"]).trim(), method);
        f.ok(&["install", "--ignore-scripts"]);
    }
    let output = f
        .command()
        .env("npm_config_package_import_method", "copy")
        .args(["get", "package-import-method"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "copy");
    let output = f
        .command()
        .env("npm_config_package_import_method", "copy")
        .args([
            "get",
            "package-import-method",
            "--package-import-method=hardlink",
        ])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "hardlink");
    assert!(
        !f.invoke(&["install", "--package-import-method=invalid"])
            .status
            .success()
    );
    f.file(".npmrc", "package-import-method=invalid\n");
    assert!(!f.invoke(&["install"]).status.success());
}

#[cfg(unix)]
#[test]
fn hoisted_hardlinks_share_cache_but_copy_modes_isolate() {
    use std::os::unix::fs::MetadataExt;
    for method in ["hardlink", "copy", "clone-or-copy"] {
        let f = Fixture::new();
        f.hoisted();
        f.single("app", "");
        f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
        f.file(".npmrc", &format!("package-import-method={method}\n"));
        f.hoisted();
        for pass in 0..2 {
            if pass == 1 {
                fs::remove_dir_all(f.root.join("node_modules")).unwrap();
            }
            f.ok(&["install", "--ignore-scripts"]);
            let project = f.root.join("node_modules/app/index.js");
            let cache = f
                .root
                .join("home/.tnpm/cache/packages-v2/app@1.0.0/package/index.js");
            assert_eq!(
                fs::metadata(&project).unwrap().ino() == fs::metadata(&cache).unwrap().ino(),
                method == "hardlink"
            );
            if method == "hardlink" {
                assert!(fs::metadata(&project).unwrap().nlink() > 1);
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn hookless_local_dependencies_preserve_registry_hardlinks() {
    use std::os::unix::fs::MetadataExt;

    let mut unlinked = Vec::new();
    for (spec, manifest) in [
        (
            "workspace:*",
            r#"{"workspaces":["packages/*"],"dependencies":{"app":"1","local":"workspace:*"}}"#,
        ),
        (
            "file:packages/local",
            r#"{"trustedDependencies":["local"],"dependencies":{"app":"1","local":"file:packages/local"}}"#,
        ),
    ] {
        let f = Fixture::new();
        f.hoisted();
        f.single("app", "");
        f.file("package.json", manifest);
        f.file(
            "packages/local/package.json",
            r#"{"name":"local","version":"1.0.0"}"#,
        );
        f.ok(&["install", "--package-import-method=hardlink"]);
        let installed = f.root.join("node_modules/app/index.js");
        let cached = f
            .root
            .join("home/.tnpm/cache/packages-v2/app@1.0.0/package/index.js");
        if fs::metadata(installed).unwrap().ino() != fs::metadata(cached).unwrap().ino() {
            unlinked.push(spec);
        }
    }
    assert!(
        unlinked.is_empty(),
        "registry files copied for {unlinked:?}"
    );
}

#[cfg(unix)]
#[test]
fn bin_chmod_breaks_the_cache_link_and_keeps_executables_working() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let f = Fixture::new();
    f.single("app", r#", "bin":{"app":"bin/cli.sh"}"#);
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    f.file(".npmrc", "package-import-method=hardlink\n");
    f.hoisted();
    f.ok(&["install", "--ignore-scripts"]);
    fs::remove_dir_all(f.root.join("node_modules")).unwrap();
    let cache = f
        .root
        .join("home/.tnpm/cache/packages-v2/app@1.0.0/package/bin/cli.sh");
    fs::set_permissions(&cache, fs::Permissions::from_mode(0o644)).unwrap();
    f.ok(&["install", "--ignore-scripts"]);
    let bin = f.root.join("node_modules/app/bin/cli.sh");
    assert_ne!(
        fs::metadata(&cache).unwrap().ino(),
        fs::metadata(&bin).unwrap().ino()
    );
    assert_eq!(
        fs::metadata(&cache).unwrap().permissions().mode() & 0o777,
        0o644
    );
    let output = std::process::Command::new(f.root.join("node_modules/.bin/app"))
        .arg("working")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "working\n");
}

#[test]
fn authorized_hooks_and_rebuild_detach_other_packages_as_well() {
    for rebuild in [false, true] {
        let f = Fixture::new();
        f.hoisted();
        f.single("mutator", r#", "scripts":{"postinstall":"node -e \"require('fs').writeFileSync('../other/index.js','changed')\""}"#);
        f.single("other", "");
        f.file(
            "package.json",
            r#"{"dependencies":{"mutator":"1","other":"1"},"trustedDependencies":["mutator"]}"#,
        );
        f.file(".npmrc", "package-import-method=hardlink\n");
        f.hoisted();
        if rebuild {
            f.ok(&["install", "--ignore-scripts"]);
            f.ok(&["rebuild"]);
        } else {
            f.ok(&["install"]);
        }
        assert_eq!(
            fs::read_to_string(f.root.join("node_modules/other/index.js")).unwrap(),
            "changed"
        );
        assert_eq!(
            fs::read_to_string(
                f.root
                    .join("home/.tnpm/cache/packages-v2/other@1.0.0/package/index.js")
            )
            .unwrap(),
            "module.exports = 42;\n"
        );
    }
}

#[cfg(unix)]
#[test]
fn warm_install_with_a_trusted_hook_keeps_the_whole_tree_private() {
    use std::os::unix::fs::MetadataExt;

    let f = Fixture::new();
    f.single("mutator", r#", "scripts":{"install":"node -e \"require('fs').writeFileSync('index.js','self'); require('fs').writeFileSync('../other/index.js','sibling')\""}"#);
    f.single("other", "");
    f.file(
        "package.json",
        r#"{"dependencies":{"mutator":"1","other":"1"},"trustedDependencies":["mutator"]}"#,
    );
    f.ok(&[
        "install",
        "--ignore-scripts",
        "--package-import-method=hardlink",
    ]);
    fs::remove_dir_all(f.root.join("node_modules")).unwrap();
    f.ok(&["install", "--offline", "--package-import-method=hardlink"]);

    for (name, content) in [("mutator", "self"), ("other", "sibling")] {
        let installed = f.root.join(format!("node_modules/{name}"));
        let cache = f
            .root
            .join(format!("home/.tnpm/cache/packages-v2/{name}@1.0.0/package"));
        assert_eq!(
            fs::read_to_string(installed.join("index.js")).unwrap(),
            content
        );
        assert_eq!(
            fs::read_to_string(cache.join("index.js")).unwrap(),
            "module.exports = 42;\n"
        );
        assert_ne!(
            fs::metadata(installed.join("package.json")).unwrap().ino(),
            fs::metadata(cache.join("package.json")).unwrap().ino()
        );
    }
}

#[cfg(unix)]
#[test]
fn an_unchanged_build_does_not_detach_cache_links_without_a_hook_run() {
    use std::os::unix::fs::MetadataExt;

    let f = Fixture::new();
    f.hoisted();
    f.single(
        "mutator",
        r#", "scripts":{"install":"echo built >> built.txt"}"#,
    );
    f.single("other", "");
    f.file(
        "package.json",
        r#"{"dependencies":{"mutator":"1","other":"1"},"trustedDependencies":["mutator"]}"#,
    );
    f.file(".npmrc", "package-import-method=hardlink\n");
    f.hoisted();
    f.ok(&["install"]);

    let cache = f
        .root
        .join("home/.tnpm/cache/packages-v2/other@1.0.0/package/index.js");
    let other = f.root.join("node_modules/other/index.js");
    fs::remove_file(&other).unwrap();
    fs::hard_link(&cache, &other).unwrap();

    f.ok(&["install", "--offline"]);
    assert_eq!(
        fs::read_to_string(f.root.join("node_modules/mutator/built.txt"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert_eq!(
        fs::metadata(&other).unwrap().ino(),
        fs::metadata(&cache).unwrap().ino()
    );

    f.file("node_modules/mutator/package.json", r#"{"name":"mutator","version":"1.0.0","scripts":{"install":"node -e \"require('fs').writeFileSync('../other/index.js','changed')\""} }"#);
    f.ok(&["install", "--offline"]);
    assert_eq!(fs::read_to_string(other).unwrap(), "changed");
    assert_eq!(fs::read_to_string(cache).unwrap(), "module.exports = 42;\n");
}

#[test]
fn root_preinstall_detaches_previously_hardlinked_packages() {
    let f = Fixture::new();
    f.hoisted();
    f.single("app", "");
    f.file(".npmrc", "package-import-method=hardlink\n");
    f.hoisted();
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    f.ok(&["install", "--ignore-scripts"]);
    f.file("package.json", r#"{"dependencies":{"app":"1"},"scripts":{"preinstall":"node -e \"require('fs').writeFileSync('node_modules/app/index.js','root')\""}}"#);
    f.ok(&["install"]);
    assert_eq!(
        fs::read_to_string(f.root.join("node_modules/app/index.js")).unwrap(),
        "root"
    );
    assert_eq!(
        fs::read_to_string(
            f.root
                .join("home/.tnpm/cache/packages-v2/app@1.0.0/package/index.js")
        )
        .unwrap(),
        "module.exports = 42;\n"
    );
}

#[cfg(unix)]
#[test]
fn root_native_build_detected_after_placement_detaches_cache_links() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    f.hoisted();
    f.single("app", "");
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    f.file(
        "fake-gyp.js",
        "require('fs').writeFileSync('node_modules/app/index.js', 'root native build');",
    );
    symlink("node_modules/app/package.json", f.root.join("binding.gyp")).unwrap();
    let out = f
        .command()
        .args(["install", "--package-import-method=hardlink"])
        .env("npm_config_node_gyp", f.root.join("fake-gyp.js"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        fs::read_to_string(f.root.join("node_modules/app/index.js")).unwrap(),
        "root native build"
    );
    assert_eq!(
        fs::read_to_string(
            f.root
                .join("home/.tnpm/cache/packages-v2/app@1.0.0/package/index.js")
        )
        .unwrap(),
        "module.exports = 42;\n"
    );
}
