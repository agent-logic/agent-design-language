//! PVF local_contract: tiny deterministic refusal fixtures; no interpreter execution.
//! Required recurrence coverage; not a substitute for clean platform delivery.
use adl_ci_contracts::languages::violations;
#[test]
fn interpreter_entrypoints_and_launches_fail() {
    for (path, source) in [
        ("tool.rb", "puts 1"),
        ("tool.py", "print(1)"),
        ("renamed", "#!/usr/bin/env python3\nprint(1)"),
        ("hidden.md", "#!/usr/bin/ruby\nputs 1"),
        ("build.sh", "python3 -c 'print(1)'"),
        ("build.sh", "env ruby -e 'puts 1'"),
        (
            "build.rs",
            "fn main() { let p = Command::new(\"python3\"); }",
        ),
        ("tool.mjs", "spawnSync('/usr/bin/ruby', ['-e','puts 1']);"),
        (".github/workflows/ci.yaml", "run: python3 -c 'print(1)'"),
        ("build.sh", "echo x; command python3 tool"),
    ] {
        assert!(
            !violations(path, false, source.as_bytes()).is_empty(),
            "{path}: {source}"
        );
    }
}
#[test]
fn documentary_references_are_inert() {
    for (path, source) in [
        (
            "docs/history.md",
            "Previously ran python3 tool.py; do not replay.",
        ),
        ("records.json", "{\"historical_command\":\"ruby old.rb\"}"),
        (
            "source.rs",
            "fn main() { let extension = if path.ends_with(\".py\") { \"Python\" } else { \"Ruby\" }; }",
        ),
        ("docs/history.yaml", "historical_command: python3 old.py"),
        ("build.sh", "# python3 was retired\ncargo test"),
        (
            "source.rs",
            "// Command::new(\"ruby\") was removed\nfn main() {}",
        ),
    ] {
        assert!(
            violations(path, false, source.as_bytes()).is_empty(),
            "{path}"
        );
    }
}

#[test]
fn rust_launch_ast_distinguishes_inert_examples() {
    for source in [
        r#"fn main() { Command::new(
 "python3"
); }"#,
        r#"fn main() { Command::new("env").args(["python3", "tool"]); }"#,
    ] {
        assert!(!violations("build.rs", false, source.as_bytes()).is_empty());
    }
    for source in [
        r##"fn main() { let historical = r#"Command::new("ruby")"#; }"##,
        r#"/* Command::new("ruby") */ fn main() {}"#,
    ] {
        assert!(violations("build.rs", false, source.as_bytes()).is_empty());
    }
}

#[test]
fn unpacked_package_members_and_opaque_payloads() {
    use adl_ci_contracts::languages::check_package;
    use std::fs;
    let dir = tempfile::tempdir().unwrap();
    assert!(check_package(dir.path()).is_err());
    fs::write(
        dir.path().join("README.md"),
        "Historical python3 tool.py command.",
    )
    .unwrap();
    assert!(check_package(dir.path()).is_ok());
    for (name, body) in [
        ("run.py", "print(1)"),
        ("renamed", "#!/usr/bin/ruby\nputs 1"),
        ("nested.tar.gz", "opaque"),
    ] {
        fs::write(dir.path().join(name), body).unwrap();
        assert!(check_package(dir.path()).is_err(), "{name}");
        fs::remove_file(dir.path().join(name)).unwrap();
    }
}
#[cfg(unix)]
#[test]
fn package_link_boundaries() {
    use adl_ci_contracts::languages::check_package;
    use std::{fs, os::unix::fs::symlink};
    let dir = tempfile::tempdir().unwrap();
    symlink("/usr/bin/python3", dir.path().join("run")).unwrap();
    assert!(check_package(dir.path()).is_err());
    fs::remove_file(dir.path().join("run")).unwrap();
    fs::write(dir.path().join("payload.py"), "print(1)").unwrap();
    symlink("payload.py", dir.path().join("run")).unwrap();
    assert!(check_package(dir.path()).is_err());
}

#[test]
fn js_calls_across_whitespace_and_inert_strings() {
    for source in [
        "spawnSync(\n\"ruby\", []);",
        "spawnSync(\"env\", [\"python3\", \"tool\"]);",
        "exec(\"python3 tool\");",
    ] {
        assert!(!violations("tool.mjs", false, source.as_bytes()).is_empty());
    }
    for source in [
        "const old = 'spawnSync(\"ruby\")';",
        "/* spawnSync(\"ruby\") */",
        "spawnSync(\"sh\", [\"-c\", \"echo python3\"]);",
    ] {
        assert!(violations("tool.mjs", false, source.as_bytes()).is_empty());
    }
    assert!(violations(
        "tool.rs",
        false,
        br#"fn main() { Command::new("sh").args(["-c", "echo python3"]); }"#
    )
    .is_empty());
}

#[test]
fn partial_literals_and_dynamic_rust_targets_refuse() {
    assert!(!violations("tool.mjs", false, br#"spawnSync("py" + "thon3", []);"#).is_empty());
    for source in [
        r#"fn main() { Command::new(program); }"#,
        r#"fn main() { Command::new(concat!("py", "thon3")); }"#,
    ] {
        assert!(!violations("tool.rs", false, source.as_bytes()).is_empty());
    }
}

#[test]
fn javascript_syntax_preserves_templates_regex_and_import_aliases() {
    for source in [
        r#"console.log(`result: ${value}`);"#,
        r#"const example = /spawnSync("ruby")/;"#,
    ] {
        assert!(violations("tool.mjs", false, source.as_bytes()).is_empty());
    }
    assert!(!violations(
        "tool.mjs",
        false,
        br#"import {spawnSync as run} from 'node:child_process'; run('ruby', []);"#
    )
    .is_empty());
}

#[test]
fn computed_commonjs_and_regex_method_boundaries() {
    for source in [
        r#"cp["spawnSync"]("ruby", []);"#,
        r#"const {spawnSync: run} = require("node:child_process"); run("ruby");"#,
    ] {
        assert!(!violations("x.mjs", false, source.as_bytes()).is_empty());
    }
    for source in [r#"/pattern/.exec(value);"#, r#"regex.exec(input);"#] {
        assert!(violations("x.mjs", false, source.as_bytes()).is_empty());
    }
}

#[test]
fn imports_bind_only_child_process_sources() {
    assert!(!violations(
        "x.mjs",
        false,
        br#"import cp from "node:child_process"; cp.exec("ruby -e 'puts 1'");"#
    )
    .is_empty());
    assert!(violations(
        "x.mjs",
        false,
        br#"import * as regex from "./regex.mjs"; regex.exec(input);"#
    )
    .is_empty());
    assert!(violations(
        "x.mjs",
        false,
        br#"import {exec as match} from "./regex.mjs"; match(input);"#
    )
    .is_empty());
}
