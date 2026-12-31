//! PVF local_contract: deterministic Git/file custody and baseline CI preservation;
//! small local resource profile, no providers; required1352scope-transfer proof.
use adl_public_contracts::root;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, process::Command};

#[test]
fn successor_guard_source_has_exact_git_custody_and_is_not_delivered() {
    let root = root();
    let record: Value = serde_json::from_slice(
        &fs::read(root.join("docs/language-cleanup/1455-guard-custody.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(record["delivered_by_1352"], false);
    assert_eq!(record["successor_issue"], 1455);
    let revision = record["revision"].as_str().unwrap();
    for row in record["files"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        let source = Command::new("git")
            .args(["show", &format!("{revision}:{path}")])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(source.status.success(), "{path}");
        assert_eq!(source.stdout.len() as u64, row["bytes"].as_u64().unwrap());
        assert_eq!(
            format!("{:x}", Sha256::digest(&source.stdout)),
            row["sha256"]
        );
        let tree = Command::new("git")
            .args(["ls-tree", revision, "--", path])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(tree.status.success());
        assert_eq!(
            String::from_utf8(tree.stdout).unwrap(),
            format!(
                "{} blob {}\t{path}\n",
                row["mode"].as_str().unwrap(),
                row["blob"].as_str().unwrap()
            )
        );
    }
    for path in [
        "language_js.rs",
        "language_rust.rs",
        "language_shell.rs",
        "language_workflow.rs",
        "languages.rs",
    ] {
        assert!(!root.join("tools/ci_contracts/src").join(path).exists());
    }
    assert!(!root.join("tools/ci_contracts/tests/languages.rs").exists());
}

#[test]
fn baseline_ci_is_unchanged_and_finished_native_schema_conversion_remains() {
    let root = root();
    let baseline = Command::new("git")
        .args([
            "show",
            "1078230c615cdd066881eb3fa5633a219724dc1e:.github/workflows/ci.yaml",
        ])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(baseline.status.success());
    assert_eq!(
        fs::read(root.join(".github/workflows/ci.yaml")).unwrap(),
        baseline.stdout
    );
    for path in [
        "tools/public_adl/run_cli_ci.sh",
        "tools/public_adl/run_package_checks.sh",
    ] {
        let source = fs::read_to_string(root.join(path)).unwrap();
        assert!(!source.contains("language-guard"));
    }
    let packages = fs::read_to_string(root.join("tools/public_adl/run_package_checks.sh")).unwrap();
    assert!(packages.contains("cargo test --locked --manifest-path tools/language_inventory/Cargo.toml --test schema_distribution"));
    assert!(packages
        .contains("cargo test --locked --manifest-path \"$manifest\" --package \"$package\""));
    assert!(packages
        .contains("cargo fmt --manifest-path \"$manifest\" --package \"$package\" -- --check"));
    assert!(packages.contains("cargo clippy --locked --manifest-path \"$manifest\" --package \"$package\" --all-targets -- -D warnings"));
    assert!(
        fs::read_to_string(root.join("tools/ci_contracts/src/lib.rs"))
            .unwrap()
            .contains("pub mod frontmatter;")
    );
    assert!(
        fs::read_to_string(root.join("docs/language-cleanup/1352-scope-and-carryover.md"))
            .unwrap()
            .contains("not delivered by #1352")
    );
}
