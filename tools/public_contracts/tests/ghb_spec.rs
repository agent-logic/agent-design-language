//! PVF local_contract: deterministic proposed-packet fixtures, small CPU/disk;
//! no runtime, providers, lifecycle effects, or empirical acceptance.
use adl_public_contracts::{ghb_spec, root};
use serde_json::{json, Value};
use std::fs;
const PACKET: &str = "docs/milestones/v0.93.2/ghb";
fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let source = root();
    let dest = temp.path().join(PACKET);
    fs::create_dir_all(&dest).unwrap();
    for name in [
        "CONTRACT_PROFILE_1414.json",
        "NORMATIVE_SPEC_1414.md",
        "MIGRATION_1414.md",
    ] {
        fs::copy(source.join(PACKET).join(name), dest.join(name)).unwrap();
    }
    let links = regex::Regex::new(r"\]\(([^)]+)\)").unwrap();
    for name in ["NORMATIVE_SPEC_1414.md", "MIGRATION_1414.md"] {
        let content = fs::read_to_string(source.join(PACKET).join(name)).unwrap();
        for link in links.captures_iter(&content) {
            let link = &link[1];
            if link.starts_with("https://") || link.starts_with('#') {
                continue;
            }
            let original = source
                .join(PACKET)
                .join(link.split('#').next().unwrap())
                .canonicalize()
                .unwrap();
            let target = temp.path().join(
                original
                    .strip_prefix(source.canonicalize().unwrap())
                    .unwrap(),
            );
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(original, target).unwrap();
        }
    }
    temp
}
#[test]
fn actual_proposed_packet_and_isolated_copy_pass() {
    ghb_spec::check(&root()).unwrap();
    let temp = fixture();
    ghb_spec::check(temp.path()).unwrap();
}
#[test]
fn changed_profile_claims_and_provenance_refuse() {
    for (pointer, value) in [
        ("/status", json!("accepted")),
        ("/first_profile/execution_admissible", json!(true)),
        ("/first_profile/max_parallel_experiments", json!(2)),
        ("/first_profile/corpus_digest", json!("invented")),
        ("/belief_modes", json!(["quantitative"])),
        ("/canonical_transitions", json!([])),
        ("/sources", json!({"source":"not-a-sha"})),
    ] {
        let temp = fixture();
        let path = temp.path().join(PACKET).join("CONTRACT_PROFILE_1414.json");
        let mut profile: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        *profile.pointer_mut(pointer).unwrap() = value;
        fs::write(path, serde_json::to_vec(&profile).unwrap()).unwrap();
        assert!(ghb_spec::check(temp.path()).is_err(), "{pointer}");
    }
    let temp = fixture();
    let path = temp.path().join(PACKET).join("CONTRACT_PROFILE_1414.json");
    let mut profile: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    profile["first_profile"]
        .as_object_mut()
        .unwrap()
        .remove("corpus_digest");
    fs::write(path, serde_json::to_vec(&profile).unwrap()).unwrap();
    assert!(ghb_spec::check(temp.path()).is_err());
}
#[test]
fn link_escape_and_private_paths_refuse() {
    for extra in [
        "\n[escape](/etc/passwd)\n",
        "\n/Users/operator/private\n",
        "\nBEGIN RSA PRIVATE KEY\n",
    ] {
        let temp = fixture();
        let path = temp.path().join(PACKET).join("NORMATIVE_SPEC_1414.md");
        let mut content = fs::read_to_string(&path).unwrap();
        content.push_str(extra);
        fs::write(path, content).unwrap();
        assert!(ghb_spec::check(temp.path()).is_err());
    }
}
