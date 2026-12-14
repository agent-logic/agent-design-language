//! PVF: synthetic retained admission inputs, no provider/service/execution effects.
use adl_public_contracts::{
    archive::{gzip, pack, sha},
    runtime_qualification::{failure_report, validate},
};
use serde_json::{json, Value};
use std::{fs, path::Path};
struct Fixture {
    temp: tempfile::TempDir,
    manifest: Value,
    pins: Value,
}
impl Fixture {
    fn new() -> Self {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/runtime_qualification_native");
        let temp = tempfile::tempdir().unwrap();
        let files: Value =
            serde_json::from_slice(&fs::read(source.join("files.json")).unwrap()).unwrap();
        for row in files.as_array().unwrap() {
            let bytes = fs::read(source.join(row["input"].as_str().unwrap())).unwrap();
            assert_eq!(sha(&bytes), row["sha256"].as_str().unwrap());
            let to = temp.path().join(row["path"].as_str().unwrap());
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::write(to, bytes).unwrap();
        }
        Self {
            temp,
            manifest: serde_json::from_slice(&fs::read(source.join("manifest.json")).unwrap())
                .unwrap(),
            pins: serde_json::from_slice(&fs::read(source.join("pins.json")).unwrap()).unwrap(),
        }
    }
    fn check(
        &self,
    ) -> std::result::Result<Value, adl_public_contracts::runtime_qualification::Failure> {
        validate(
            &self.manifest,
            self.temp.path(),
            &self.temp.path().join("protected"),
            &self.pins,
        )
    }
    fn rejected(&self, code: &str) {
        assert_eq!(self.check().unwrap_err().code, code);
    }
    fn producer(&mut self, issue: u64, mutation: impl FnOnce(&mut Value)) {
        let row = self.manifest["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["producer_issue"] == issue)
            .unwrap();
        let path = self
            .temp
            .path()
            .join(row["producer_artifact"]["path"].as_str().unwrap());
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        mutation(&mut value);
        let bytes = serde_json::to_vec(&value).unwrap();
        let new = sha(&bytes);
        fs::write(path, bytes).unwrap();
        self.pins["expected_artifacts"][issue.to_string()]["producer"] = json!(new);
        for row in self.manifest["rows"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .filter(|r| r["producer_issue"] == issue)
        {
            let old = row["producer_artifact"]["sha256"].clone();
            row["producer_artifact"]["sha256"] = json!(new);
            for hash in row["independent_review"]["artifact_sha256s"]
                .as_array_mut()
                .unwrap()
            {
                if *hash == old {
                    *hash = json!(new);
                }
            }
        }
    }
    fn archive(&mut self, ending: &str, mutation: impl FnOnce(&mut Value), refresh: bool) {
        let row = self.manifest["rows"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|r| r["producer_issue"] == 901)
            .unwrap();
        let path = self
            .temp
            .path()
            .join("protected")
            .join(row["protected_archive"]["path"].as_str().unwrap());
        let mut files =
            adl_public_contracts::archive::unpack(&fs::read(&path).unwrap(), true).unwrap();
        let key = files.keys().find(|k| k.ends_with(ending)).unwrap().clone();
        let mut value: Value = serde_json::from_slice(&files[&key].0).unwrap();
        mutation(&mut value);
        let bytes = serde_json::to_vec(&value).unwrap();
        let member_sha = sha(&bytes);
        files.get_mut(&key).unwrap().0 = bytes;
        let packed = gzip(&pack(&files).unwrap()).unwrap();
        let archive_sha = sha(&packed);
        fs::write(path, packed).unwrap();
        let old_archive = row["protected_archive"]["sha256"].clone();
        row["protected_archive"]["sha256"] = json!(archive_sha);
        let member = row["protected_members"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|m| m["path"] == key)
            .unwrap();
        let old_member = member["sha256"].clone();
        member["sha256"] = json!(member_sha);
        for hash in row["independent_review"]["artifact_sha256s"]
            .as_array_mut()
            .unwrap()
        {
            if *hash == old_archive {
                *hash = json!(archive_sha);
            } else if *hash == old_member {
                *hash = json!(member_sha);
            }
        }
        if refresh {
            self.pins["expected_artifacts"]["901"]["archive"] = json!(archive_sha);
            self.pins["expected_members"]["901"][key] = json!(member_sha);
        }
    }
}
#[test]
fn five_row_positive_fixture_never_grants_release() {
    let f = Fixture::new();
    let result = f.check().unwrap();
    let expected: Value = serde_json::from_str(include_str!(
        "fixtures/runtime_qualification_native/expected_synthetic_result.json"
    ))
    .unwrap();
    assert_eq!(result, expected);
    assert_eq!(result["complete"], 5);
    assert_eq!(result["excluded"], 0);
    assert_eq!(result["release_authorized"], false);
}
#[test]
fn criterion_source_producer_scenario_and_review_negatives() {
    for (pointer, bad, code) in [
        (
            "/rows/0/criterion_text",
            json!("changed"),
            "criterion_identity",
        ),
        (
            "/rows/0/criterion_digest",
            json!("0".repeat(64)),
            "criterion_identity",
        ),
        (
            "/rows/0/canonical_source_revision",
            json!("stale"),
            "criterion_source_revision",
        ),
        (
            "/rows/0/producer_revision",
            json!("0".repeat(40)),
            "producer_revision",
        ),
        (
            "/rows/0/required_scenarios",
            json!(["wrong"]),
            "required_scenarios_mismatch",
        ),
        (
            "/rows/0/execution_profile",
            json!("synthetic metadata"),
            "execution_profile_mismatch",
        ),
        (
            "/rows/0/producer_artifact/sha256",
            json!("0".repeat(64)),
            "canonical_artifact_identity",
        ),
        (
            "/rows/0/independent_review/result",
            json!("missing"),
            "independent_review_missing",
        ),
        (
            "/rows/0/independent_review/reviewer",
            json!("fixture-author"),
            "self_authored_approval",
        ),
        (
            "/rows/0/producer_issue",
            json!(900),
            "cross_criterion_substitution",
        ),
        ("/historical_boundary", json!({}), "historical_boundary"),
        (
            "/release_authorized",
            json!(true),
            "release_authority_boundary",
        ),
        (
            "/rows/0/independent_review/unresolved_findings",
            json!(["open"]),
            "unresolved_review_findings",
        ),
        ("/residual_risks", json!([]), "residual_risk_boundary"),
        (
            "/rows/0/review_evidence/receipt_evidence_digest",
            json!("0".repeat(64)),
            "typed_review_evidence_digest_mismatch",
        ),
    ] {
        let mut f = Fixture::new();
        *f.manifest.pointer_mut(pointer).unwrap() = bad;
        f.rejected(code);
    }
    let mut f = Fixture::new();
    f.manifest["rows"].as_array_mut().unwrap().pop();
    f.rejected("five_row_denominator");
    let mut f = Fixture::new();
    f.manifest["rows"][1]["protected_members"]
        .as_array_mut()
        .unwrap()
        .pop();
    f.rejected("protected_member_set");
}
#[test]
fn missing_execution_archives_and_review_path_escape_refuse() {
    for (issue, field, code) in [
        (899, "execution_archives", "execution_archive_unavailable"),
        (852, "execution_archive", "execution_archive_unavailable"),
    ] {
        let f = Fixture::new();
        let row = f.manifest["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["producer_issue"] == issue)
            .unwrap();
        let archive = if issue == 899 {
            &row[field][0]
        } else {
            &row[field]
        };
        fs::remove_file(f.temp.path().join(archive["path"].as_str().unwrap())).unwrap();
        f.rejected(code);
    }
    let mut f = Fixture::new();
    f.manifest["rows"][0]["review_evidence"]["path"] = json!("../outside.md");
    f.rejected("protected_review_evidence_path");
}
#[test]
fn timeout_outcome_and_deadline_substitution_refuse() {
    let mut f = Fixture::new();
    f.archive(
        "/timeout-result.json",
        |v| v["final_status"] = json!("succeeded"),
        true,
    );
    f.rejected("provider_timeout_outcomes");
    let mut f = Fixture::new();
    f.archive(
        "/timeout-request.json",
        |v| v["attempt_policy"]["timeout_ms"] = json!(999),
        true,
    );
    f.rejected("provider_timeout_deadline_binding");
}
#[test]
fn refreshed_hashes_do_not_hide_provider_or_runtime_outcome_changes() {
    let mut f = Fixture::new();
    f.producer(901, |v| {
        v["scenarios"]["recovery"]["terminal"]["status"] = json!("failed")
    });
    f.rejected("provider_scenario_outcomes");
    let mut f = Fixture::new();
    f.producer(852, |v| v["scope"] = json!("different profile"));
    f.rejected("runtime_execution_profile");
}
#[test]
fn install_provenance_and_coherent_archive_cannot_replace_pins() {
    let mut f = Fixture::new();
    f.archive(
        "/receipt.json",
        |v| v["artifacts"] = json!({"csm":{}}),
        true,
    );
    f.rejected("provider_install_provenance");
    let mut f = Fixture::new();
    f.archive("/checkpoint.json", |v| v["extra"] = json!(true), false);
    f.rejected("canonical_artifact_identity");
}
#[test]
fn late_failure_preserves_prior_rows_and_full_denominator() {
    let mut f = Fixture::new();
    let last = f.manifest["rows"].as_array().unwrap().len() - 1;
    f.manifest["rows"][last]["producer_revision"] = json!("stale");
    let failure = f.check().unwrap_err();
    let report = failure_report(&failure, &f.pins);
    assert_eq!(report["complete"], 4);
    assert_eq!(report["missing"], 0);
    assert_eq!(report["rows"].as_array().unwrap().len(), 5);
    assert_eq!(report["release_authorized"], false);
}

#[test]
fn original_protected_evidence_substitution_cases_remain_rejected() {
    let mut f = Fixture::new();
    f.archive(
        "/timeout-result.json",
        |v| v["failure"]["kind"] = json!("provider_error"),
        true,
    );
    f.rejected("provider_timeout_outcomes");
    let mut f = Fixture::new();
    f.producer(901, |v| {
        v["scenarios"]
            .as_object_mut()
            .unwrap()
            .remove("interruption");
    });
    f.rejected("provider_scenario_denominator");
    let mut f = Fixture::new();
    f.archive(
        "/proxy-requests.json",
        |v| v[0]["request_id"] = json!("substituted"),
        true,
    );
    f.rejected("provider_proxy_cross_link");
    let mut f = Fixture::new();
    f.archive(
        "/receipt.json",
        |v| v["source_revision"] = json!("0".repeat(40)),
        true,
    );
    f.rejected("provider_runtime_cross_link");
    let mut f = Fixture::new();
    f.archive(
        "/runtime-observations.json",
        |v| v["paid_calls"] = json!(999),
        false,
    );
    f.rejected("canonical_artifact_identity");
    let mut f = Fixture::new();
    f.manifest["rows"][1]["protected_members"][0]["sha256"] = json!("0".repeat(64));
    f.rejected("protected_member_set");
}
