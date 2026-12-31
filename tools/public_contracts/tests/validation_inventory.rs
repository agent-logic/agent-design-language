//! PVF: public lexical/surface metadata only; retired Runtime source tests stay retired.
use adl_public_contracts::validation_inventory::{
    build, git_files, load_features, load_manifest, markdown,
};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};
fn write(root: &Path, path: &str, body: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}
struct Fixture {
    temp: tempfile::TempDir,
    files: Vec<String>,
    manifest: std::path::PathBuf,
    families: std::path::PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let files = [
            "adl/src/lib.rs",
            "adl/src/bin/cli.rs",
            "adl/tests/integration.rs",
            "adl-schema/src/lib.rs",
            "adl/tools/test_orphan.sh",
            "adl/tools/run_lane.py",
            "docs/README.md",
            ".github/workflows/unknown.yaml",
            "adl/Cargo.toml",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        for path in &files {
            write(
                root,
                path,
                if path.ends_with(".rs") {
                    "#[test]\nfn marker() {}\n/// ```rust\n/// example\n/// ```\n"
                } else {
                    "fixture text\n"
                },
            );
        }
        write(root,"adl/Cargo.toml","[package]\nname=\"adl\"\nversion=\"0.1.0\"\n[features]\ncoverage-doc=[\"z\",\"a\"]\nslow-proof-tests=[]\n");
        let manifest = root.join("manifest.json");
        fs::write(&manifest,serde_json::to_vec(&json!({"schema_version":"adl.validation_lane_selector.v1","lanes":[{"lane_class":"docs","path_hints":["docs/**"]}],"rust_path_hints":["adl/**","adl-schema/**"],"release_gate_hints":["adl/Cargo.toml"],"ownership_overrides":[{"owner":"adl","paths":["adl/**"]}]})).unwrap()).unwrap();
        let families = root.join("families.json");
        fs::write(
            &families,
            r#"{"schema_version":"adl.slow_proof_families.v1","families":[]}"#,
        )
        .unwrap();
        Self {
            temp,
            files,
            manifest,
            families,
        }
    }
    fn build(&self) -> anyhow::Result<Value> {
        build(
            self.temp.path(),
            &self.files,
            &load_manifest(&self.manifest)?,
            &load_features(&self.temp.path().join("adl/Cargo.toml"))?,
            &self.manifest,
            &self.families,
        )
    }
}
#[test]
fn declaration_counts_owner_override_and_partial_unknown_rows() {
    let f = Fixture::new();
    let v = f.build().unwrap();
    assert_eq!(v["rust"]["rust_lib_unit_tests"]["file_count"], 2);
    assert_eq!(v["rust"]["rust_bin_tests"]["test_entry_count"], 1);
    assert_eq!(v["rust"]["rust_doc_tests"]["doc_test_block_count"], 4);
    assert_eq!(
        v["feature_inventory"]["coverage-doc"]["members"],
        json!(["a", "z"])
    );
    let rows = v["unknown_or_unclassified_surfaces"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["path"] == "adl/tools/test_orphan.sh"
        && r["classification_status"] == "partial"
        && r["missing_fields"] == json!(["lane_class"])));
    assert!(
        rows.iter()
            .any(|r| r["path"] == "adl/tools/run_lane.py"
                && r["classification_status"] == "unmatched")
    );
    assert!(rows
        .iter()
        .any(|r| r["path"] == ".github/workflows/unknown.yaml"
            && r["classification_status"] == "unmatched"));
    let rendered = markdown(&v).unwrap();
    assert!(rendered.contains("## Unknown or unclassified surfaces"));
    assert!(rendered.contains("owner=adl lane=unknown resource=normal"));
}
#[test]
fn python_lexical_whitespace_and_word_predicates_are_preserved() {
    let f = Fixture::new();
    write(
        f.temp.path(),
        "adl/src/lib.rs",
        "#[\u{1c}test]\n#[test\u{301}]\n#[test²]\n/// ```rust\u{301}\n/// ```rust²\n",
    );
    let v = f.build().unwrap();
    assert_eq!(v["rust"]["rust_lib_unit_tests"]["test_entry_count"], 3);
    assert_eq!(v["rust"]["rust_doc_tests"]["doc_test_block_count"], 4);
    write(
        f.temp.path(),
        "adl/src/lib.rs",
        "#[test#[test]\n/// ```rust text ```rust²\n/// ```rust\n",
    );
    let v = f.build().unwrap();
    assert_eq!(v["rust"]["rust_lib_unit_tests"]["test_entry_count"], 3);
    assert_eq!(v["rust"]["rust_doc_tests"]["doc_test_block_count"], 5);
}
#[test]
fn invalid_ownership_and_retired_runtime_configuration_refuse() {
    let f = Fixture::new();
    for overrides in [
        json!({}),
        json!([{"owner":"adl","paths":[]}]),
        json!([{"owner":"adl","paths":["adl/**"],"extra":true}]),
    ] {
        fs::write(&f.manifest,serde_json::to_vec(&json!({"schema_version":"adl.validation_lane_selector.v1","ownership_overrides":overrides})).unwrap()).unwrap();
        assert!(load_manifest(&f.manifest).is_err());
    }
    let f = Fixture::new();
    fs::write(&f.families,serde_json::to_vec(&json!({"schema_version":"adl.slow_proof_families.v1","families":[{"id":"private","feature":"private-feature"}]})).unwrap()).unwrap();
    assert!(f
        .build()
        .unwrap_err()
        .to_string()
        .contains("Historical Runtime source inventory is unavailable"));
}
#[test]
fn cli_json_markdown_files_and_usage_errors() {
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let tmp = tempfile::tempdir().unwrap();
    let json = tmp.path().join("inventory.json");
    let markdown = tmp.path().join("inventory.md");
    let out = Command::new(binary)
        .args(["validation-inventory", "--format=json", "--json-out"])
        .arg(&json)
        .arg("--markdown-out")
        .arg(&markdown)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stdout).unwrap(),
        serde_json::from_slice::<Value>(&fs::read(json).unwrap()).unwrap()
    );
    assert!(fs::read_to_string(markdown)
        .unwrap()
        .starts_with("# Validation Inventory"));
    for args in [
        vec!["--format", "unknown"],
        vec!["--unknown"],
        vec!["--manifest"],
    ] {
        let out = Command::new(binary)
            .arg("validation-inventory")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}
#[test]
fn git_paths_are_nul_framed_instead_of_quoted_or_split() {
    let tmp = tempfile::tempdir().unwrap();
    write(
        tmp.path(),
        "adl/tests/line\nname.rs",
        "#[test]\nfn fixture(){}\n",
    );
    for args in [vec!["init", "-q"], vec!["add", "."]] {
        let git_status = Command::new("git")
            .arg("-C")
            .arg(tmp.path())
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(git_status);
    }
    assert_eq!(
        git_files(tmp.path()).unwrap(),
        vec!["adl/tests/line\nname.rs"]
    );
}
