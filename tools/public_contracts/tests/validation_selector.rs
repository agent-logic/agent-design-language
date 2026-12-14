//! PVF local_contract: deterministic public manifest and lane-selection refusals;
//! small CPU/filesystem, no validation execution, provider or release authority.
use adl_public_contracts::{
    root,
    validation_selector::{load_manifest, matches, select, validate_manifest},
};
use serde_json::json;
fn manifest() -> serde_json::Value {
    load_manifest(&root().join("adl/config/validation_lane_selector.public.v1.json")).unwrap()
}
#[test]
fn private_fallback_duplicate_and_incomplete_vpp_refuse() {
    let valid = manifest();
    let mut bad = valid.clone();
    bad["special_surfaces"]["rust_pr_fast"]["planner"] = json!("pr_fast");
    assert!(validate_manifest(&bad).is_err());
    let mut bad = valid.clone();
    let first = bad["lanes"][0].clone();
    bad["lanes"].as_array_mut().unwrap().push(first);
    assert!(validate_manifest(&bad).is_err());
    let mut bad = valid.clone();
    bad["lanes"][0]["vpp_record"] = json!({"contract_version":"v1"});
    assert!(validate_manifest(&bad).is_err());
}
#[test]
fn public_plan_retains_obligations_without_claiming_proof() {
    let root = root();
    let path = root.join("adl/config/validation_lane_selector.public.v1.json");
    let m = manifest();
    let plan = select(&root, &path, &m, &["adl/src/main.rs".into()]).unwrap();
    assert_eq!(plan.value["schema_version"], "adl.validation_lane_plan.v1");
    assert!(plan.value["lanes"]
        .as_object()
        .unwrap()
        .contains_key("public_source"));
    assert_eq!(
        plan.value["deferred_obligations"],
        m["deferred_obligations"]
    );
    let empty = select(&root, &path, &m, &[]).unwrap();
    assert_eq!(empty.value["aggregate_status"], "skipped");
    assert_eq!(empty.value["pr_publication_sufficient"], false);
}
#[test]
fn glob_paths_include_nested_and_newline_git_names() {
    assert!(matches("docs/a/b.md", &[json!("docs/*.md")]).unwrap());
    assert!(matches("docs/a\nb.md", &[json!("docs/*.md")]).unwrap());
    assert!(matches("a.rs", &[json!("[ab].rs")]).unwrap());
    assert!(!matches("c.rs", &[json!("[ab].rs")]).unwrap());
    assert!(matches("x[abc", &[json!("x[abc")]).unwrap());
}

#[test]
fn malformed_truthy_selectors_do_not_fall_back_to_hints() {
    let mut value = manifest();
    value["lanes"][0]["path_selectors"] = json!("invalid");
    value["lanes"][0]["path_hints"] = json!(["README.md"]);
    assert!(validate_manifest(&value).is_err());
}

#[test]
fn ambiguous_character_classes_refuse_before_selection() {
    for pattern in ["[a&&b]", "[a~~b]", "[a--b]", "[a||b]"] {
        assert!(matches("a", &[json!(pattern)]).is_err());
        assert!(matches(pattern, &[json!(pattern)]).is_err());
        assert!(matches("a", &[json!("*"), json!(pattern)]).is_err());
        let mut bad = manifest();
        bad["lanes"][0]["path_selectors"] = json!([pattern]);
        assert!(validate_manifest(&bad).is_err());
    }
}
#[test]
fn cli_manifest_git_and_usage_refusals_keep_exit_two() {
    use std::{fs, process::Command};
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let temp = tempfile::tempdir().unwrap();
    let bad = temp.path().join("invalid.json");
    fs::write(&bad, "{}").unwrap();
    for args in [
        vec!["--manifest", bad.to_str().unwrap()],
        vec!["--base", "refs/heads/1352-definitely-missing-ref"],
        vec!["--unknown"],
        vec!["--manifest"],
    ] {
        let out = Command::new(binary)
            .arg("validation-selector")
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("select_validation_lanes:"));
    }
}
#[test]
fn opt_in_run_uses_pinned_shell_and_keeps_json_clean() {
    use std::{fs, process::Command};
    let root = root();
    let mut m = manifest();
    m["lanes"] = json!([{"id":"probe","lane_class":"fast_unit","default_surface":"public","path_selectors":["probe.txt"],"command":"printf native-output","run_command":"printf native-output","reason":"fixture"}]);
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("manifest.json");
    let changes = temp.path().join("changes");
    fs::write(&config, serde_json::to_vec(&m).unwrap()).unwrap();
    fs::write(&changes, "probe.txt\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .arg("validation-selector")
        .args([
            "--manifest",
            config.to_str().unwrap(),
            "--changed-files",
            changes.to_str().unwrap(),
            "--json",
            "--run",
        ])
        .env("PATH", temp.path())
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(plan["run_status"], "passed");
    assert_eq!(plan["lanes"]["probe"]["run_status"], "passed");
    assert!(String::from_utf8_lossy(&out.stderr).contains("native-output"));
}

#[test]
fn git_observation_retains_rename_endpoints_and_nul_framed_names() {
    use adl_public_contracts::validation_selector::changed_git;
    use std::{fs, process::Command};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q"]);
    fs::write(root.join("old.txt"), "same bytes\n").unwrap();
    git(&["add", "."]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "-qm",
        "base",
    ]);
    let base = git(&["rev-parse", "HEAD"]);
    fs::rename(root.join("old.txt"), root.join("new\nname.txt")).unwrap();
    git(&["add", "-A"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "-qm",
        "rename",
    ]);
    assert_eq!(
        changed_git(root, &base, "HEAD", false).unwrap(),
        vec!["new\nname.txt", "old.txt"]
    );
    fs::write(root.join("untracked\tname"), "x").unwrap();
    assert_eq!(
        changed_git(root, "HEAD", "HEAD", true).unwrap(),
        vec!["untracked\tname"]
    );
    assert!(changed_git(root, "missing-ref", "HEAD", false).is_err());
}
