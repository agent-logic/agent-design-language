//! PVF: tiny local ZIPs and byte comparisons; no download or deployment.
use adl_public_contracts::gcp_diagram::render;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn archive(root: &Path, name: &str, data: &[u8]) -> std::path::PathBuf {
    let member = root.join(name);
    fs::write(&member, data).unwrap();
    let archive = root.join(format!("{name}.zip"));
    let archive_status = Command::new("/usr/bin/zip")
        .args(["-q", "-j"])
        .arg(&archive)
        .arg(&member)
        .status()
        .unwrap()
        .success();
    assert!(archive_status);
    archive
}
#[test]
fn pinned_archive_icons_and_layout_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let core = archive(root, "core.svg", b"abc");
    let legacy = archive(root, "legacy.svg", b"abcd");
    let mut spec: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(
            adl_public_contracts::root()
                .join(adl_public_contracts::gcp_diagram::DIRECTORY)
                .join("ICON_PROVENANCE.json"),
        )
        .unwrap(),
    )
    .unwrap();
    spec["archives"]["core"]["sha256"] = json!(hash(&fs::read(&core).unwrap()));
    spec["archives"]["legacy"]["sha256"] = json!(hash(&fs::read(&legacy).unwrap()));
    for row in spec["icons"].as_object_mut().unwrap().values_mut() {
        let core = row["collection"] == "core";
        row["member"] = json!(if core { "core.svg" } else { "legacy.svg" });
        row["sha256"] = json!(hash(if core { b"abc" } else { b"abcd" }));
    }
    let out = root.join("out");
    render(
        &core,
        &legacy,
        &out,
        "<svg>{{ICON:compute_engine}}{{ICON:cloud_nat}}</svg>",
        &spec,
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(out.join("GCP_ARCHITECTURE.svg")).unwrap(),
        "<svg>data:image/svg+xml;base64,YWJjdata:image/svg+xml;base64,YWJjZA==</svg>"
    );
    let actual: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("ICON_PROVENANCE.json")).unwrap()).unwrap();
    assert_eq!(actual, spec);
    for (pointer, value) in [
        ("/archives/core/sha256", json!("0".repeat(64))),
        ("/icons/compute_engine/sha256", json!("0".repeat(64))),
        ("/icons/compute_engine/member", json!("*.svg")),
        ("/icons/compute_engine/collection", json!("other")),
    ] {
        let mut bad = spec.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(
            render(&core, &legacy, &out, "{{ICON:core}}", &bad).is_err(),
            "{pointer}"
        );
    }
    assert!(render(&core, &legacy, &out, "{{ICON:missing}}", &spec).is_err());
    spec["icons"].as_object_mut().unwrap().remove("cloud_run");
    assert!(render(&core, &legacy, &out, "<svg/>", &spec).is_err());
}
#[test]
fn cli_preserves_help_and_usage_status() {
    for args in [
        vec![],
        vec!["--unknown"],
        vec!["--core-icons=x"],
        vec!["--legacy-icons"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
            .arg("gcp-diagram")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
    }
    for flag in ["-h", "--help"] {
        let help_status = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
            .args(["gcp-diagram", flag])
            .output()
            .unwrap()
            .status
            .success();
        assert!(help_status);
    }
}
