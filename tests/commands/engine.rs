use crate::support::Fixture;

#[test]
fn rejects_unsupported_engine() {
    let f = Fixture::new();
    let output = f.invoke(&["run", "--engine=deno", "entry.js"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("engine must be node or bun"));
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::{env, fs, os::unix::fs::PermissionsExt};

    fn fixture() -> (Fixture, std::ffi::OsString) {
        let f = Fixture::new();
        f.file(
            "bin/bun",
            "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 1.4.5; exit; fi\nif [ \"$1\" = run ]; then shift 3; fi\nTNPM_TEST_ENGINE=bun exec \"$TNPM_TEST_NODE\" \"$@\"\n",
        );
        fs::set_permissions(f.root.join("bin/bun"), fs::Permissions::from_mode(0o755)).unwrap();
        let path = env::join_paths(
            std::iter::once(f.root.join("bin"))
                .chain(env::split_paths(&env::var_os("PATH").unwrap())),
        )
        .unwrap();
        (f, path)
    }

    fn run(f: &Fixture, path: &std::ffi::OsStr, args: &[&str]) -> String {
        let output = f
            .command()
            .env("PATH", path)
            .env(
                "TNPM_TEST_NODE",
                env::split_paths(&env::var_os("PATH").unwrap())
                    .map(|dir| dir.join("node"))
                    .find(|bin| bin.is_file())
                    .unwrap(),
            )
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    #[test]
    fn selects_engine_for_entries_scripts_and_bins() {
        let (f, path) = fixture();
        let js =
            "console.log(process.env.TNPM_TEST_ENGINE || 'node', process.argv.slice(2).join(' '));";
        f.file("entry.js", js);
        f.file(
            "node_modules/.bin/example-bin",
            &format!("#!/usr/bin/env node\n{js}"),
        );
        fs::set_permissions(
            f.root.join("node_modules/.bin/example-bin"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        f.file(
            "package.json",
            r#"{"engines":{"bun":">=1"},"scripts":{"pretest":"node entry.js pre","test":"example-bin","posttest":"node entry.js post"}}"#,
        );
        assert_eq!(
            run(
                &f,
                &path,
                &["run", "entry.js", "--", "--flag", "with space"]
            ),
            "bun --flag with space\n"
        );
        assert_eq!(
            run(&f, &path, &["run", "test", "--", "with space"]),
            "bun pre\nbun with space\nbun post\n"
        );
        assert_eq!(run(&f, &path, &["exec", "example-bin", "arg"]), "bun arg\n");
        assert_eq!(
            run(&f, &path, &["run", "--engine", "node", "entry.js", "arg"]),
            "node arg\n"
        );
        f.file("package.json", r#"{"engines":{"node":">=22","bun":">=1"}}"#);
        assert_eq!(run(&f, &path, &["run", "entry.js", "arg"]), "node arg\n");
        assert_eq!(
            run(&f, &path, &["--engine=bun", "run", "entry.js", "arg"]),
            "bun arg\n"
        );
        f.file(".npmrc", "engine=bun\n");
        assert_eq!(run(&f, &path, &["run", "entry.js", "arg"]), "bun arg\n");
        assert_eq!(
            run(&f, &path, &["--engine=node", "run", "entry.js", "arg"]),
            "node arg\n"
        );
    }

    #[test]
    fn install_switch_rebuilds_trusted_dependency_scripts() {
        let (f, path) = fixture();
        f.hoisted();
        let record = "require('fs').appendFileSync('engine.txt', (process.env.TNPM_TEST_ENGINE || 'node') + '\\n');";
        let dep = f.package_files(
            "dep",
            "1.0.0",
            r#", "scripts":{"install":"node record.js"}"#,
            &[("package/record.js", record)],
        );
        f.registry("dep", "1.0.0", &[("1.0.0", dep)]);
        f.file("record.js", record);
        f.file(
            "package.json",
            r#"{"dependencies":{"dep":"1"},"trustedDependencies":["dep"],"scripts":{"install":"node record.js"}}"#,
        );
        run(&f, &path, &["install"]);
        run(&f, &path, &["install", "--engine=bun"]);
        run(&f, &path, &["install", "--engine=bun"]);
        run(&f, &path, &["install", "--engine=node"]);
        let read = |file| fs::read_to_string(f.root.join(file)).unwrap();
        assert_eq!(read("node_modules/dep/engine.txt"), "node\nbun\nnode\n");
        assert_eq!(read("engine.txt"), "node\nbun\nbun\nnode\n");
    }

    #[test]
    fn strict_install_checks_the_selected_bun_version() {
        let (f, path) = fixture();
        f.file("package.json", r#"{"engines":{"bun":">=1.0.0"}}"#);
        run(&f, &path, &["install", "--engine-strict"]);
        f.file("package.json", r#"{"engines":{"bun":">=2.0.0"}}"#);
        let output = f
            .command()
            .env("PATH", &path)
            .args(["install", "--engine-strict"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("requires bun@>=2.0.0, current 1.4.5")
        );
        run(&f, &path, &["install", "--engine-strict", "--engine=node"]);
    }

    #[test]
    fn failed_bun_engine_check_preserves_an_isolated_install() {
        let (f, path) = fixture();
        f.single("app", r#", "engines":{"bun":">=2.0.0"}"#);
        f.file("package.json", r#"{"dependencies":{"app":"1"}}"#);
        run(&f, &path, &["install", "--node-linker=isolated"]);
        assert!(f.root.join("node_modules/.tnpm-layout").is_file());
        f.file(
            "package.json",
            r#"{"engines":{"bun":">=1.0.0"},"dependencies":{"app":"1"}}"#,
        );
        let output = f
            .command()
            .env("PATH", &path)
            .args(["install", "--engine-strict", "--node-linker=isolated"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("requires bun@>=2.0.0"));
        assert!(f.root.join("node_modules/.tnpm-layout").is_file());
        assert!(f.root.join("node_modules/app/package.json").is_file());
    }
}
