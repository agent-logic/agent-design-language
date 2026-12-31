//! PVF: isolated Git/JSON/transcript integrity; no Cargo builds or test bodies.
use adl_public_contracts::{
    archive::sha,
    revision_inventory::{
        build_environment, cases, collector_hash, derive, identity, profile, verify,
        LEGACY_COLLECTOR, SCHEMA,
    },
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path, process::Command};
struct Fixture {
    temp: tempfile::TempDir,
    revision: String,
    commands: Vec<Value>,
    report: Value,
}
fn git(root: &Path, args: &[&str]) -> String {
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
    String::from_utf8(out.stdout).unwrap().trim().into()
}
impl Fixture {
    fn add(&mut self, role: &str, argv: Value, stdout: &str) {
        let index = self.commands.len();
        let mut record = json!({"role":role,"argv":argv,"exit_code":0});
        for (stream, content) in [("stdout", stdout), ("stderr", "")] {
            let name = format!("{index}.{stream}");
            fs::write(self.temp.path().join(&name), content).unwrap();
            record[stream] = json!({"file":name,"sha256":sha(content.as_bytes())});
        }
        self.commands.push(record);
    }
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("adl")).unwrap();
        fs::write(
            root.join("adl/Cargo.toml"),
            "[package]\nname=\"adl\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        fs::write(root.join("adl/Cargo.lock"), "version = 4\n").unwrap();
        git(root, &["init", "-q"]);
        git(root, &["add", "."]);
        git(
            root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "fixture",
            ],
        );
        let revision = git(root, &["rev-parse", "HEAD"]);
        let mut f = Self {
            temp,
            revision,
            commands: vec![],
            report: Value::Null,
        };
        let target =
            json!({"name":"adl","kind":["lib"],"src_path":"SNAPSHOT/adl/src/lib.rs","test":true});
        let metadata = json!({"packages":[{"name":"adl","manifest_path":"SNAPSHOT/adl/Cargo.toml","features":{},"targets":[target]}]});
        f.add(
            "rustc",
            json!(["rustc", "+1.92.0", "-vV"]),
            "rustc 1.92.0\nhost: fixture-host\n",
        );
        f.add(
            "metadata",
            json!([
                "cargo",
                "+1.92.0",
                "metadata",
                "--manifest-path",
                "SNAPSHOT/adl/Cargo.toml",
                "--locked",
                "--no-deps",
                "--format-version",
                "1"
            ]),
            &metadata.to_string(),
        );
        f.add("build",json!(["cargo","+1.92.0","test","--manifest-path","SNAPSHOT/adl/Cargo.toml","--locked","--package","adl","--tests","--no-run","--message-format=json"]),&(json!({"reason":"compiler-artifact","profile":{"test":true},"features":[],"executable":"TARGET/debug/deps/adl","target":target}).to_string()+"\n"));
        f.add(
            "list:lib:adl",
            json!(["TARGET/debug/deps/adl", "--list", "--format", "terse"]),
            "unit::one: test\nunit::ignored: test\n",
        );
        f.add(
            "ignored:lib:adl",
            json!([
                "TARGET/debug/deps/adl",
                "--list",
                "--ignored",
                "--format",
                "terse"
            ]),
            "unit::ignored: test\n",
        );
        f.add(
            "doctest",
            json!([
                "cargo",
                "+1.92.0",
                "test",
                "--manifest-path",
                "SNAPSHOT/adl/Cargo.toml",
                "--locked",
                "--package",
                "adl",
                "--doc",
                "--",
                "--list"
            ]),
            "adl/src/lib.rs - Example (line 1): test\n",
        );
        f.report = json!({"collector_sha256":LEGACY_COLLECTOR,"schema":SCHEMA,"identity":identity(f.temp.path(),&f.revision).unwrap(),"profile":profile(),"commands":f.commands,"rustc":"rustc 1.92.0\nhost: fixture-host\n","limitations":[]});
        f.report.as_object_mut().unwrap().extend(
            derive(f.temp.path(), &f.commands)
                .unwrap()
                .as_object()
                .unwrap()
                .clone(),
        );
        f
    }
    fn verify(&self, report: &Value) -> anyhow::Result<Value> {
        let path = self.temp.path().join("inventory.json");
        fs::write(&path, serde_json::to_vec(report).unwrap()).unwrap();
        verify(self.temp.path(), &path, Some(&self.revision))
    }
    fn rejected(&self, mutate: impl FnOnce(&mut Value), message: &str) {
        let mut report = self.report.clone();
        mutate(&mut report);
        let error = self.verify(&report).unwrap_err();
        assert!(error.to_string().contains(message), "{error:#}");
    }
}
#[test]
fn measured_fixture_legacy_and_native_generations_preserve_identity() {
    let f = Fixture::new();
    let report = f.verify(&f.report).unwrap();
    assert_eq!(report["counts"]["enumerated_cases"], 2);
    assert_eq!(report["counts"]["test_bodies_run"], 0);
    let mut native = f.report.clone();
    native["collector_sha256"] = json!(collector_hash());
    f.verify(&native).unwrap();
    f.rejected(
        |v| v["collector_sha256"] = json!("0".repeat(64)),
        "collector source",
    );
}
#[test]
fn profile_target_case_and_claim_tampering_refuse() {
    let f = Fixture::new();
    for (pointer, value, message) in [
        ("/profile/manifest", json!("Cargo.toml"), "profile"),
        ("/profile/features", json!("all"), "profile"),
        ("/counts/enumerated_cases", json!(54), "counts"),
        (
            "/identity/manifest_sha256",
            json!("0".repeat(64)),
            "source identity",
        ),
        ("/rustc", json!("invented"), "toolchain"),
    ] {
        f.rejected(|v| *v.pointer_mut(pointer).unwrap() = value, message);
    }
    f.rejected(
        |v| {
            let duplicate = v["targets"][0].clone();
            v["targets"].as_array_mut().unwrap().push(duplicate);
        },
        "targets",
    );
    f.rejected(|v| v["targets"] = json!([]), "targets");
    f.rejected(
        |v| v["behavior_reduction"] = json!(true),
        "unsupported claim",
    );
    f.rejected(
        |v| {
            v["targets"][0]["cases"].as_array_mut().unwrap().pop();
        },
        "targets",
    );
}
#[test]
fn command_transcript_feature_and_omission_tampering_refuse() {
    let f = Fixture::new();
    f.rejected(
        |v| v["commands"][3]["argv"] = json!(["echo", "unit::one: test"]),
        "command mismatch",
    );
    f.rejected(|v| v["commands"][2]["exit_code"] = json!(1), "mismatch");
    f.rejected(
        |v| {
            v["commands"][2]["argv"]
                .as_array_mut()
                .unwrap()
                .push(json!("--all-features"))
        },
        "command/profile",
    );
    f.rejected(
        |v| {
            v["commands"].as_array_mut().unwrap().remove(3);
        },
        "omitted",
    );
    fs::write(f.temp.path().join("3.stdout"), "different: test\n").unwrap();
    assert!(f
        .verify(&f.report)
        .unwrap_err()
        .to_string()
        .contains("digest mismatch"));
    let f = Fixture::new();
    let path = f.temp.path().join("2.stdout");
    let mut artifact: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    artifact["features"] = json!(["slow-proof-tests"]);
    let bytes = serde_json::to_vec(&artifact).unwrap();
    fs::write(path, &bytes).unwrap();
    let mut report = f.report.clone();
    report["commands"][2]["stdout"]["sha256"] = json!(sha(&bytes));
    assert!(f
        .verify(&report)
        .unwrap_err()
        .to_string()
        .contains("artifact feature"));
}
#[test]
fn environment_scope_configuration_and_duplicate_cases_refuse() {
    let f = Fixture::new();
    let home = f.temp.path().join("cargo-home");
    let inherited = BTreeMap::from([
        ("PATH".into(), "/bin".into()),
        ("CARGO_HOME".into(), home.to_str().unwrap().into()),
        ("RUSTC".into(), "/other/rustc".into()),
        ("RUSTFLAGS".into(), "other".into()),
        ("RUSTC_WRAPPER".into(), "wrapper".into()),
        ("CARGO_BUILD_TARGET".into(), "other".into()),
        ("CARGO_BUILD_RUSTFLAGS".into(), "other".into()),
    ]);
    let env =
        build_environment(f.temp.path(), &f.temp.path().join("target"), 2, &inherited).unwrap();
    for key in [
        "RUSTC",
        "RUSTFLAGS",
        "RUSTC_WRAPPER",
        "CARGO_BUILD_TARGET",
        "CARGO_BUILD_RUSTFLAGS",
    ] {
        assert!(!env.contains_key(key));
    }
    fs::create_dir(&home).unwrap();
    fs::write(home.join("config.toml"), "[build]\ntarget=\"other\"\n").unwrap();
    assert!(
        build_environment(f.temp.path(), &f.temp.path().join("target"), 2, &inherited)
            .unwrap_err()
            .to_string()
            .contains("Cargo configuration")
    );
    assert!(cases("same: test\nsame: test\n").is_err());
    assert_eq!(
        cases("one: test\rtwo: test\u{85}three: benchmark\r\n")
            .unwrap()
            .len(),
        3
    );
}
#[test]
fn cli_output_separation_and_exact_revision() {
    let f = Fixture::new();
    f.verify(&f.report).unwrap();
    let path = f.temp.path().join("inventory.json");
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let out = Command::new(binary)
        .args(["revision-inventory", "verify", "--repo"])
        .arg(f.temp.path())
        .arg("--inventory")
        .arg(&path)
        .args(["--expected-revision", &f.revision])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stdout).unwrap()["status"],
        "verified"
    );
    assert!(out.stderr.is_empty());
    let out = Command::new(binary)
        .args(["revision-inventory", "verify", "--repo"])
        .arg(f.temp.path())
        .arg("--inventory")
        .arg(path)
        .args(["--expected-revision", &"0".repeat(40)])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("wrong revision"));
}

#[cfg(unix)]
#[test]
fn composed_and_forward_symlink_targets_cannot_escape_snapshots() {
    use adl_public_contracts::revision_inventory::{
        extract_snapshot, snapshot_link_target, validate_snapshot_links,
    };
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::os::unix::fs::symlink(".", root.join("d")).unwrap();
    assert!(snapshot_link_target(root, root, Path::new("d/..")).is_err());
    fs::remove_file(root.join("d")).unwrap();
    std::os::unix::fs::symlink("future", root.join("d")).unwrap();
    snapshot_link_target(root, root, Path::new("d/../target")).unwrap();
    std::os::unix::fs::symlink("d/../target", root.join("z")).unwrap();
    std::os::unix::fs::symlink(".", root.join("future")).unwrap();
    assert!(validate_snapshot_links(root).is_err());
    let f = Fixture::new();
    std::os::unix::fs::symlink(".", f.temp.path().join("d")).unwrap();
    std::os::unix::fs::symlink("d/..", f.temp.path().join("z")).unwrap();
    git(f.temp.path(), &["add", "d", "z"]);
    git(
        f.temp.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "links",
        ],
    );
    let revision = git(f.temp.path(), &["rev-parse", "HEAD"]);
    let output = tempfile::tempdir().unwrap();
    assert!(extract_snapshot(f.temp.path(), &revision, output.path()).is_err());
}
#[cfg(unix)]
#[test]
fn snapshot_permissions_match_readonly_measurement_profile() {
    use adl_public_contracts::revision_inventory::protect_snapshot;
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("dir")).unwrap();
    fs::write(root.join("dir/source.rs"), "source").unwrap();
    fs::write(root.join("executable"), "native fixture").unwrap();
    fs::set_permissions(root.join("executable"), fs::Permissions::from_mode(0o755)).unwrap();
    protect_snapshot(root).unwrap();
    for (path, expected) in [
        (root.to_owned(), 0o555),
        (root.join("dir"), 0o555),
        (root.join("executable"), 0o555),
        (root.join("dir/source.rs"), 0o444),
    ] {
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            expected
        );
    }
    fs::set_permissions(root, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(root.join("dir"), fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn immutable_git_snapshot_extracts_and_verifies_without_building() {
    use adl_public_contracts::revision_inventory::{extract_snapshot, verify_snapshot};
    let f = Fixture::new();
    let output = tempfile::tempdir().unwrap();
    extract_snapshot(f.temp.path(), &f.revision, output.path()).unwrap();
    assert_eq!(
        verify_snapshot(f.temp.path(), &f.revision, output.path()).unwrap(),
        2
    );
    fs::write(output.path().join("adl/Cargo.toml"), "changed").unwrap();
    assert!(verify_snapshot(f.temp.path(), &f.revision, output.path()).is_err());
}

#[test]
fn git_pax_long_names_and_link_targets_preserve_blob_identity() {
    use adl_public_contracts::revision_inventory::{extract_snapshot, verify_snapshot};
    let f = Fixture::new();
    let name = format!("{}.rs", "x".repeat(120));
    let path = format!("adl/{name}");
    fs::write(f.temp.path().join(&path), "fixture bytes").unwrap();
    git(f.temp.path(), &["add", &path]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&name, f.temp.path().join("adl/long-link")).unwrap();
        git(f.temp.path(), &["add", "adl/long-link"]);
    }
    git(
        f.temp.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "long names",
        ],
    );
    let revision = git(f.temp.path(), &["rev-parse", "HEAD"]);
    let output = tempfile::tempdir().unwrap();
    extract_snapshot(f.temp.path(), &revision, output.path()).unwrap();
    assert_eq!(
        verify_snapshot(f.temp.path(), &revision, output.path()).unwrap(),
        if cfg!(unix) { 4 } else { 3 }
    );
}

#[test]
fn measured_stream_normalization_preserves_python_text_ingestion_contract() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("windows.stdout");
    fs::write(&path, b"first\r\nsecond\rthird\n").unwrap();
    let text = adl_public_contracts::revision_inventory::measurement_text(&path).unwrap();
    assert_eq!(text.as_bytes(), b"first\nsecond\nthird\n");
    assert_eq!(sha(text.as_bytes()), sha(b"first\nsecond\nthird\n"));
}
