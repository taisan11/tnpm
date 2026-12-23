//! CLI integration tests: output.
#[cfg(unix)]
use crate::support;
use crate::support::Fixture;

#[test]
fn package_commands_list_actual_changes_in_both_layouts() {
    for linker in ["--node-linker=hoisted", "--node-linker=isolated"] {
        let f = Fixture::new();
        f.single("app", r#", "dependencies":{"leaf":"1"}"#);
        f.single("leaf", "");
        f.single("extra", "");
        f.file("package.json", r#"{"dependencies":{"app":"^1.0.0"}}"#);
        let run = |command, args: &[&str]| {
            let mut all = vec![command, linker, "--ignore-scripts", "--no-save"];
            all.extend_from_slice(args);
            f.ok(&all)
        };
        assert_eq!(run("install", &[]), "+ app@1.0.0\n\ninstalled 2 packages\n");
        assert_eq!(run("install", &[]), "No package changes.\n");
        f.releases("leaf", "1.1.0", &[("1.0.0", ""), ("1.1.0", "")]);
        assert_eq!(run("update", &["--no-cache"]), "updated 1 package\n");
        f.releases(
            "app",
            "1.1.0",
            &[("1.0.0", r#", "dependencies":{"leaf":"1"}"#), ("1.1.0", "")],
        );
        assert_eq!(
            run("add", &["extra", "--no-cache"]),
            "~ app 1.0.0 -> 1.1.0\n+ extra@1.0.0\n\ninstalled 1 package, updated 1 package, removed 1 package\n"
        );
        assert_eq!(
            run("remove", &["app"]),
            "- app@1.1.0\n\nremoved 2 packages\n"
        );
        assert_eq!(run("uninstall", &["app"]), "No package changes.\n");
    }
}

#[test]
fn package_results_escape_control_characters_in_versions() {
    let f = Fixture::new();
    f.file("package.json", "{}");
    f.file(
        "node_modules/app/package.json",
        r#"{"name":"app","version":"1.0.0\u001b\n"}"#,
    );
    assert_eq!(
        f.ok(&["remove", "app", "--ignore-scripts"]),
        "- app@1.0.0\\u{1b}\\n\n\nremoved 1 package\n"
    );
}

#[test]
fn package_results_include_versionless_workspace_links() {
    for linker in ["--node-linker=hoisted", "--node-linker=isolated"] {
        let f = Fixture::new();
        f.file("package.json", r#"{"workspaces":["packages/*"]}"#);
        f.file("packages/local/package.json", r#"{"name":"local"}"#);
        let install = ["install", linker, "--ignore-scripts"];
        assert_eq!(f.ok(&install), "+ local\n\ninstalled 1 package\n");
        assert!(f.root.join("node_modules/local/package.json").is_file());
        assert_eq!(f.ok(&install), "No package changes.\n");
        if linker == "--node-linker=isolated" {
            f.file("package.json", "{}");
            assert_eq!(f.ok(&install), "- local\n\nremoved 1 package\n");
            assert!(!f.root.join("node_modules/local").exists());
            assert!(f.root.join("packages/local/package.json").is_file());
        }
    }
}

#[test]
fn package_results_list_removed_workspace_direct_dependencies() {
    let f = Fixture::new();
    f.single("app", r#", "dependencies":{"leaf":"1"}"#);
    f.single("leaf", "");
    f.file("package.json", r#"{"workspaces":["packages/*"]}"#);
    f.file(
        "packages/web/package.json",
        r#"{"name":"web","dependencies":{"app":"^1.0.0"}}"#,
    );
    assert_eq!(
        f.ok(&["install", "--ignore-scripts"]),
        "+ app@1.0.0\n+ web\n\ninstalled 3 packages\n"
    );
    f.file("packages/web/package.json", r#"{"name":"web"}"#);
    assert_eq!(
        f.ok(&["update", "--ignore-scripts"]),
        "- app@1.0.0\n\nremoved 2 packages\n"
    );
}

#[test]
#[cfg(unix)]
fn run_supports_separator_before_script_and_exposes_original_lifecycle_script() {
    let f = Fixture::new();
    f.file(
        "package.json",
        r#"{"scripts":{"pretest":"printf 'pre:%s:%s\\n' \"$npm_lifecycle_event\" \"$npm_lifecycle_script\"","test":"printf 'main:%s:%s\\n' \"$npm_lifecycle_event\" \"$npm_lifecycle_script\"","posttest":"printf 'post:%s:%s\\n' \"$npm_lifecycle_event\" \"$npm_lifecycle_script\""}}"#,
    );
    let expected = concat!(
        "pre:pretest:printf 'pre:%s:%s\\n' \"$npm_lifecycle_event\" \"$npm_lifecycle_script\"\n",
        "main:test:printf 'main:%s:%s\\n' \"$npm_lifecycle_event\" \"$npm_lifecycle_script\"\n",
        "post:posttest:printf 'post:%s:%s\\n' \"$npm_lifecycle_event\" \"$npm_lifecycle_script\"\n",
    );
    assert_eq!(f.ok(&["run", "--", "test"]), expected);
    assert!(!f.invoke(&["run", "--", "missing"]).status.success());
    assert!(
        f.invoke(&["run", "--if-present", "--", "missing"])
            .status
            .success()
    );
}

#[test]
#[cfg(unix)]
fn run_separator_forwards_arguments_without_interpreting_flags() {
    let f = Fixture::new();
    f.file("package.json", r#"{"scripts":{"test":"printf '<%s>\\n'"}}"#);
    for args in [
        &["run", "--", "test", "hello world", "--json"][..],
        &["run", "test", "--", "hello world", "--json"][..],
    ] {
        assert_eq!(f.ok(args), "<hello world>\n<--json>\n");
    }
    f.file(
        "package.json",
        r#"{"scripts":{"test":"printf '%s\\n' \"$npm_lifecycle_script\"; :"}}"#,
    );
    assert_eq!(
        f.ok(&["run", "--", "test", "extra argument"]),
        "printf '%s\\n' \"$npm_lifecycle_script\"; :\n"
    );
}

#[test]
#[cfg(unix)]
fn quiet_and_printing_lifecycle_scripts_do_not_add_blank_terminal_lines() {
    let f = Fixture::new();
    f.single("app", r#", "scripts":{"postinstall":":"}"#);
    f.file("package.json", r#"{"dependencies":{"app":"1"},"trustedDependencies":["app"],"scripts":{"preinstall":":","install":":","postinstall":":"}}"#);
    let output = f.invoke_tty(&["install", "--json"], "xterm-256color");
    assert!(output.status.success());
    nojson::RawJson::parse(&String::from_utf8(output.stdout).unwrap()).unwrap();
    let error =
        support::strip_ansi(&String::from_utf8(output.stderr).unwrap()).replace("\r\n", "\n");
    assert_eq!(
        error.matches('\n').count(),
        1,
        "quiet hooks must reuse the progress row: {error:?}"
    );
    assert!(!error.contains("\n\n"), "{error:?}");
    f.file("package.json", r#"{"dependencies":{"app":"1"},"trustedDependencies":["app"],"scripts":{"preinstall":"echo complete-line-marker","install":":","postinstall":"printf partial-line-marker"}}"#);
    let output = f.invoke_tty(&["update", "--json"], "xterm-256color");
    assert!(output.status.success());
    nojson::RawJson::parse(&String::from_utf8(output.stdout).unwrap()).unwrap();
    let error =
        support::strip_ansi(&String::from_utf8(output.stderr).unwrap()).replace("\r\n", "\n");
    assert!(
        error
            .lines()
            .any(|line| line.rsplit('\r').next() == Some("complete-line-marker")),
        "{error:?}"
    );
    assert!(
        error
            .lines()
            .any(|line| line.rsplit('\r').next() == Some("partial-line-marker")),
        "{error:?}"
    );
    assert!(!error.contains("\n\n"), "{error:?}");
}

#[test]
fn every_command_finishes_with_build_version_on_stderr_and_preserves_exit_codes() {
    let f = Fixture::new();
    f.file("package.json", r#"{"scripts":{"fail":"exit 7"}}"#);
    let footer = format!(
        "tnpm v{}({})",
        env!("CARGO_PKG_VERSION"),
        env!("TNPM_BUILD_COMMIT")
    );
    for (args, code) in [
        (&["--help"][..], 0),
        (&["cache", "--json"][..], 0),
        (&["install", "--ignore-scripts", "--json"][..], 0),
        (&["unknown-command"][..], 1),
        (&["run", "fail"][..], 7),
        (&["view", "unknown"][..], 1),
    ] {
        let output = f
            .command()
            .args(args)
            .env("TNPM_BUILD_COMMIT", "runtime-value-must-not-be-used")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            error.lines().last(),
            Some(footer.as_str()),
            "{args:?}: {error}"
        );
        assert_eq!(error.lines().filter(|line| *line == footer).count(), 1);
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(!stdout.contains(&footer));
        if args.contains(&"--json") {
            nojson::RawJson::parse(&stdout).unwrap();
        }
    }
}

#[test]
#[cfg(unix)]
fn nested_lifecycle_invocations_do_not_repeat_build_version_footer() {
    let f = Fixture::new();
    f.file(
        "package.json",
        r#"{"scripts":{"outer":"\"$npm_execpath\" run inner","inner":"printf 'inner-output\\n'"}}"#,
    );
    let output = f.invoke(&["run", "outer"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "inner-output\n");
    let footer = format!(
        "tnpm v{}({})",
        env!("CARGO_PKG_VERSION"),
        env!("TNPM_BUILD_COMMIT")
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        error.lines().filter(|line| *line == footer).count(),
        1,
        "{error}"
    );
}

#[test]
fn install_logs_short_phase_counters_on_stderr() {
    use std::collections::BTreeMap;
    let f = Fixture::new();
    f.hoisted();
    f.single("app", r#", "dependencies":{"child":"1"}"#);
    f.single("child", "");
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    let output = f.invoke(&["install", "--ignore-scripts", "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    nojson::RawJson::parse(&String::from_utf8(output.stdout).unwrap()).unwrap();
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!error.contains('\r'));
    assert!(!error.contains('\x1b'));
    assert!(!error.contains("http://"), "{error}");
    assert!(!error.contains("https://"), "{error}");
    assert!(!error.contains("HTTP GET"), "{error}");
    assert!(!error.contains("node_modules"), "{error}");
    let mut phases = BTreeMap::new();
    for line in error.lines() {
        if matches!(line, "Resolving" | "Preparing") || line.starts_with("tnpm v") {
            continue;
        }
        let (phase, counts) = line.split_once(" [").unwrap();
        let counts = counts.strip_suffix(']').unwrap();
        let (done, total) = counts.split_once('/').unwrap();
        let (done, total) = (
            done.parse::<usize>().unwrap(),
            total.parse::<usize>().unwrap(),
        );
        assert!(done <= total);
        assert!(
            matches!(phase, "Resolving" | "Preparing" | "Linking"),
            "{line}"
        );
        if let Some(previous) = phases.insert(phase, (done, total)) {
            assert!(previous.0 <= done && previous.1 <= total, "{line}");
            assert_ne!(previous, (done, total), "{line}");
        }
    }
    assert_eq!(phases["Resolving"], (2, 2));
    assert_eq!(phases["Preparing"], (2, 2));
    assert_eq!(phases["Linking"], (2, 2));
    assert!(error.contains("Preparing [0/2]\n"), "{error}");
    assert!(error.contains("Linking [0/2]\n"), "{error}");
    let output = f.invoke(&["install", "--ignore-scripts"]);
    assert!(output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(error.lines().count(), 2, "{error}");
    assert_eq!(error.lines().next(), Some("Resolving"), "{error}");
    let output = f.invoke(&["ci", "--ignore-scripts"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Preparing [2/2]"));
}

#[test]
#[cfg(unix)]
fn terminal_progress_replaces_one_row_without_hiding_warnings_scripts_or_footer() {
    let f = Fixture::new();
    f.file(".npmrc", "legacy-peer-deps=false\n");
    f.single("plugin", r#", "peerDependencies":{"host":"^1"}"#);
    let host = f.package("host", "2.0.0", "");
    f.registry("host", "2.0.0", &[("2.0.0", host)]);
    f.file("package.json", r#"{"dependencies":{"plugin":"1","host":"2"},"scripts":{"postinstall":"printf terminal-script-marker"}}"#);
    let output = f.invoke_tty(&["install", "--json"], "xterm-256color");
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{error}");
    nojson::RawJson::parse(&String::from_utf8(output.stdout).unwrap()).unwrap();
    assert!(error.contains("\r\x1b[2K"), "{error:?}");
    assert!(error.contains("Resolving ["), "{error:?}");
    let error = support::strip_ansi(&error);
    let warning = error
        .find("tnpm: warning: overriding peer dependency")
        .unwrap();
    assert!(error[..warning].ends_with('\r'), "{error:?}");
    assert!(
        error
            .lines()
            .any(|line| line.rsplit('\r').next() == Some("terminal-script-marker")),
        "{error:?}"
    );
    assert_eq!(
        error
            .lines()
            .last()
            .and_then(|line| line.rsplit('\r').next()),
        Some(
            format!(
                "tnpm v{}({})",
                env!("CARGO_PKG_VERSION"),
                env!("TNPM_BUILD_COMMIT")
            )
            .as_str()
        )
    );
}

#[test]
#[cfg(unix)]
fn terminal_progress_is_cleared_before_an_install_error() {
    let f = Fixture::new();
    f.file("package.json", r#"{"scripts":{"preinstall":"exit 7"}}"#);
    let output = f.invoke_tty(&["install", "--json"], "xterm-256color");
    assert_eq!(output.status.code(), Some(7));
    let error = String::from_utf8(output.stderr).unwrap();
    let (progress, diagnostic) = error.rsplit_once("\r\x1b[2K").unwrap();
    assert!(progress.contains("Running scripts ["), "{error:?}");
    assert!(!progress.contains('\n'), "{error:?}");
    assert!(
        support::strip_ansi(diagnostic).starts_with("tnpm: preinstall script failed"),
        "{error:?}"
    );
}

#[test]
#[cfg(unix)]
fn dumb_terminals_keep_plain_progress_logs() {
    let f = Fixture::new();
    f.file("package.json", "{}");
    let output = f.invoke_tty(&["install", "--ignore-scripts"], "dumb");
    assert!(output.status.success());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!error.contains('\x1b'));
    assert_eq!(error.lines().next(), Some("Resolving"), "{error}");
}

#[test]
fn install_and_update_json_keep_lifecycle_output_on_stderr() {
    let f = Fixture::new();
    f.single(
        "app",
        r#", "scripts":{"install":"echo dependency-install-marker"}"#,
    );
    f.file("package.json", r#"{"dependencies":{"app":"1"},"scripts":{"preinstall":"echo root-preinstall-marker","postinstall":"echo root-postinstall-marker","echo":"echo explicit-run-marker"}}"#);
    for command in ["install", "update"] {
        let output = f.invoke(&[command, "--json", "--trust", "app"]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        nojson::RawJson::parse(&stdout).unwrap();
        assert!(!stdout.contains("marker"));
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("Running scripts ["));
        assert!(error.contains("root-preinstall-marker"));
        assert!(error.contains("root-postinstall-marker"));
        assert!(!error.contains("dependency-install-marker"));
    }
    let output = f.invoke(&["update", "--json", "--ignore-scripts"]);
    assert!(output.status.success());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("marker"));
    assert_eq!(f.ok(&["run", "echo"]), "explicit-run-marker\n");
    f.file("package.json", r#"{"dependencies":{"app":"1"},"scripts":{"preinstall":"echo failed-script-marker; exit 9"}}"#);
    let output = f.invoke(&["update", "--json"]);
    assert_eq!(output.status.code(), Some(9));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("failed-script-marker"));
}

#[test]
#[cfg(unix)]
fn dependency_lifecycle_and_native_build_output_is_suppressed_unless_it_fails() {
    let f = Fixture::new();
    f.single(
        "prebuild-dep",
        r#", "scripts":{"install":"echo node-pre-gyp-stdout; echo node-pre-gyp-stderr >&2"}"#,
    );
    f.file(
        "native-dep/package.json",
        r#"{"name":"native-dep","version":"1.0.0"}"#,
    );
    f.file("native-dep/binding.gyp", "{}");
    f.file(
        "gyp.cjs",
        "console.log('node-gyp-stdout'); console.error('node-gyp-stderr');",
    );
    f.file(
        "package.json",
        r#"{"dependencies":{"prebuild-dep":"1","native-dep":"file:native-dep"},"trustedDependencies":["prebuild-dep","native-dep"]}"#,
    );
    let output = f
        .command()
        .args(["install"])
        .env("npm_config_node_gyp", f.root.join("gyp.cjs"))
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("node-pre-gyp"), "{stdout}");
    assert!(!stdout.contains("node-gyp"), "{stdout}");
    assert!(!stderr.contains("node-pre-gyp"), "{stderr}");
    assert!(!stderr.contains("node-gyp"), "{stderr}");

    f.single(
        "broken-dep",
        r#", "scripts":{"install":"echo broken-stdout; echo broken-stderr >&2; exit 6"}"#,
    );
    f.file(
        "package.json",
        r#"{"dependencies":{"broken-dep":"1"},"trustedDependencies":["broken-dep"]}"#,
    );
    let output = f.invoke(&["install", "--json"]);
    assert_eq!(output.status.code(), Some(6));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("broken-stdout"), "{stderr}");
    assert!(stderr.contains("broken-stderr"), "{stderr}");
}

#[test]
fn malformed_json_reports_the_file_and_original_cause() {
    let f = Fixture::new();
    for file in ["package.json", "tnpm-lock.json"] {
        f.file("package.json", r#"{"name":"fixture"}"#);
        f.file(file, "[");
        let out = f.invoke(&["install", "--ignore-scripts"]);
        assert_eq!(out.status.code(), Some(1));
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.starts_with("tnpm: could not parse "), "{stderr}");
        assert!(stderr.contains(file), "{stderr}");
        assert!(stderr.contains("  caused by: "), "{stderr}");
        assert!(!f.root.join("node_modules").exists());
    }
}

#[test]
fn silent_loglevel_and_color_flags_control_footer_and_ansi() {
    let f = Fixture::new();
    f.single("app", "");
    f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
    let output = f
        .command()
        .args(["install", "--ignore-scripts", "--silent"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("tnpm v"), "{stderr}");
    assert!(!stderr.contains("Resolving"), "{stderr}");
    let colored = f
        .command()
        .args(["install", "--ignore-scripts", "--color=always"])
        .output()
        .unwrap();
    assert!(colored.status.success());
    assert!(String::from_utf8(colored.stdout).unwrap().contains('\x1b'));
    let plain = f
        .command()
        .args(["install", "--ignore-scripts", "--color=never"])
        .output()
        .unwrap();
    assert!(plain.status.success());
    assert!(!String::from_utf8(plain.stdout).unwrap().contains('\x1b'));
    let quiet = f
        .command()
        .args(["install", "--ignore-scripts", "--quiet"])
        .output()
        .unwrap();
    assert!(quiet.status.success());
    assert!(!String::from_utf8(quiet.stderr).unwrap().contains("tnpm v"));
}
