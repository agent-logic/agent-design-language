//! PVF local_contract: deterministic local JSON/archive correspondence and
//! refusal fixtures, bounded CPU/disk; no SSH, provider, model or remote execution.
use adl_public_contracts::nessus_portable_data::{write_artifact, write_execution};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn put(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

#[test]
#[cfg(unix)]
fn summary_artifact_redacts_nested_values_and_preserves_first_path_only() {
    let t = tempfile::tempdir().unwrap();
    let request = t.path().join("request.json");
    let summary = t.path().join("summary.json");
    let artifacts = t.path().join("artifacts");
    fs::create_dir(&artifacts).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&artifacts, fs::Permissions::from_mode(0o700)).unwrap();
    put(
        &request,
        &json!({"artifact_policy":{"paths":["nested/summary.json","other/empty/log.txt"]}}),
    );
    put(
        &summary,
        &json!({"note":"λ😀","nested":["/home/example/private", "Bearer synthetic-credential"],"ok":true}),
    );
    write_artifact(&request, &summary, &artifacts).unwrap();
    let bytes = fs::read(artifacts.join("nested/summary.json")).unwrap();
    let actual: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        actual,
        json!({"note":"λ😀","nested":["<machine-path-redacted>","Bearer <credential-redacted>"],"ok":true})
    );
    assert!(bytes.ends_with(b"\n"));
    assert_eq!(bytes,b"{\"nested\":[\"<machine-path-redacted>\",\"Bearer <credential-redacted>\"],\"note\":\"\\u03bb\\ud83d\\ude00\",\"ok\":true}\n");
    assert!(bytes.windows(6).any(|w| w == b"\\u03bb"));
    assert!(artifacts.join("other/empty").is_dir());
    assert!(!artifacts.join("other/empty/log.txt").exists());
    for path in [
        "../escape",
        "/escape",
        "",
        "nested/../escape",
        "nested\\escape",
    ] {
        put(&request, &json!({"artifact_policy":{"paths":[path]}}));
        assert!(
            write_artifact(&request, &summary, &artifacts).is_err(),
            "{path}"
        );
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(t.path(), artifacts.join("alias")).unwrap();
        put(
            &request,
            &json!({"artifact_policy":{"paths":["alias/escape"]}}),
        );
        assert!(write_artifact(&request, &summary, &artifacts).is_err());
        assert!(!t.path().join("escape").exists());
    }
}

#[test]
#[cfg(unix)]
fn private_artifact_ownership_and_create_only_outputs_are_required() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("artifacts");
    fs::create_dir(&root).unwrap();
    let request = t.path().join("request.json");
    let summary = t.path().join("summary.json");
    put(
        &request,
        &json!({"artifact_policy":{"paths":["summary.json"]}}),
    );
    put(&summary, &json!({"status":"passed"}));
    fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(write_artifact(&request, &summary, &root).is_err());
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    let ownership = fs::File::open(&root).unwrap();
    ownership.lock().unwrap();
    assert!(write_artifact(&request, &summary, &root).is_err());
    drop(ownership);
    let victim = t.path().join("victim");
    fs::write(&victim, b"unchanged").unwrap();
    fs::hard_link(&victim, root.join("summary.json")).unwrap();
    assert!(write_artifact(&request, &summary, &root).is_err());
    assert_eq!(fs::read(&victim).unwrap(), b"unchanged");
    fs::remove_file(root.join("summary.json")).unwrap();
    write_artifact(&request, &summary, &root).unwrap();
    assert_eq!(
        fs::metadata(root.join("summary.json"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert!(write_artifact(&request, &summary, &root).is_err());
}

fn arguments(t: &Path, code: i64, fetched: bool, executor: &str) -> Vec<String> {
    [
        t.join("request.json").display().to_string(),
        "revision".into(),
        "100".into(),
        "200".into(),
        code.to_string(),
        fetched.to_string(),
        executor.into(),
        t.join("summary.json").display().to_string(),
        t.join("logs.tar.gz").display().to_string(),
    ]
    .into()
}

#[test]
fn execution_outcomes_cleanup_and_fallback_match_the_retained_contract() {
    let t = tempfile::tempdir().unwrap();
    let output = t.path().join("execution.json");
    put(
        &t.path().join("request.json"),
        &json!({"requested_platform":"linux","fallback":"offer_local"}),
    );
    for (code, fetched, class, complete, expected, offered) in [
        (0, true, "", true, "passed", false),
        (0, false, "", true, "failed", false),
        (130, true, "capacity", true, "cancelled", false),
        (124, true, "capacity", true, "timed_out", false),
        (1, true, "cancelled", true, "cancelled", false),
        (1, true, "timeout", true, "timed_out", false),
        (1, true, "capacity", true, "provider_unavailable", true),
        (
            1,
            true,
            "authentication",
            false,
            "provider_unavailable",
            false,
        ),
        (
            1,
            false,
            "provider_availability",
            true,
            "provider_unavailable",
            true,
        ),
        (1, true, "validation", true, "failed", false),
    ] {
        put(
            &t.path().join("summary.json"),
            &json!({"failure_class":class,"cleanup":{"attempted":true,"complete":complete,"detail":null}}),
        );
        write_execution(&output, &arguments(t.path(), code, fetched, "ssh")).unwrap();
        let actual: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        assert_eq!(actual["outcome"], expected);
        assert_eq!(actual["fallback"]["offered"], offered);
        assert_eq!(actual["fallback"]["ran"], false);
        assert_eq!(actual["cleanup"]["complete"], complete);
        assert_eq!(
            actual["platform"],
            json!({"os":"linux","architecture":"x86_64","native":true,"qualification":"live"})
        );
        assert_eq!(actual["started_unix_ms"], 100);
        assert_eq!(actual["finished_unix_ms"], 200);
        assert_eq!(actual["redaction_passed"], true);
    }
    put(
        &t.path().join("summary.json"),
        &json!({"failure_class":"capacity"}),
    );
    write_execution(&output, &arguments(t.path(), 1, false, "local")).unwrap();
    let actual: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    assert_eq!(actual["platform"]["native"], false);
    assert_eq!(actual["platform"]["qualification"], "fixture");
    assert_eq!(actual["cleanup"]["complete"], false);
    assert_eq!(actual["fallback"]["offered"], false);
    put(
        &t.path().join("request.json"),
        &json!({"requested_platform":"linux","fallback":"disabled"}),
    );
    put(
        &t.path().join("summary.json"),
        &json!({"failure_class":"capacity","cleanup":{"complete":true}}),
    );
    write_execution(&output, &arguments(t.path(), 1, false, "local")).unwrap();
    let actual: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    assert_eq!(actual["fallback"]["offered"], false);
}

#[test]
fn archive_content_and_incomplete_key_markers_cannot_claim_redaction() {
    let t = tempfile::tempdir().unwrap();
    let output = t.path().join("execution.json");
    put(
        &t.path().join("request.json"),
        &json!({"requested_platform":"linux","fallback":"disabled"}),
    );
    for content in [
        "ordinary diagnostic",
        "Bearer synthetic-credential",
        "Bearer\u{1c}synthetic-credential",
        "-----BEGIN PRIVATE KEY-----",
    ] {
        put(
            &t.path().join("summary.json"),
            &json!({"note":"ordinary diagnostic"}),
        );
        let encoder = flate2::write::GzEncoder::new(
            fs::File::create(t.path().join("logs.tar.gz")).unwrap(),
            flate2::Compression::default(),
        );
        let mut archive = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o600);
        header.set_cksum();
        archive
            .append_data(&mut header, "diagnostic.log", content.as_bytes())
            .unwrap();
        archive.into_inner().unwrap().finish().unwrap();
        write_execution(&output, &arguments(t.path(), 0, true, "local")).unwrap();
        let actual: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        assert_eq!(actual["redaction_passed"], content == "ordinary diagnostic");
    }
    fs::remove_file(t.path().join("logs.tar.gz")).unwrap();
    put(
        &t.path().join("summary.json"),
        &json!({"note":"-----BEGIN PRIVATE KEY-----"}),
    );
    write_execution(&output, &arguments(t.path(), 0, true, "local")).unwrap();
    let actual: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    assert_eq!(actual["redaction_passed"], false);
    assert!(write_execution(&output, &arguments(t.path(), 0, true, "local")[..8]).is_err());
    fs::write(t.path().join("logs.tar.gz"), b"not an archive").unwrap();
    fs::write(&output, b"prior-result").unwrap();
    assert!(write_execution(&output, &arguments(t.path(), 0, true, "local")).is_err());
    assert_eq!(fs::read(&output).unwrap(), b"prior-result");
}

#[test]
fn entire_decompressed_archive_is_bounded_before_tar_entry_processing() {
    use std::io::Write;
    let t = tempfile::tempdir().unwrap();
    put(
        &t.path().join("request.json"),
        &json!({"requested_platform":"linux","fallback":"disabled"}),
    );
    put(
        &t.path().join("summary.json"),
        &json!({"note":"ordinary diagnostic"}),
    );
    let mut encoder = flate2::write::GzEncoder::new(
        fs::File::create(t.path().join("logs.tar.gz")).unwrap(),
        flate2::Compression::fast(),
    );
    // Header and skipped-entry bytes count too, not merely accepted regular files.
    let chunk = vec![0u8; 1024 * 1024];
    for _ in 0..65 {
        encoder.write_all(&chunk).unwrap();
    }
    encoder.finish().unwrap();
    let output = t.path().join("execution.json");
    let error = write_execution(&output, &arguments(t.path(), 0, true, "local")).unwrap_err();
    assert!(error
        .to_string()
        .contains("decompressed archive byte limit"));
    assert!(!output.exists());
}

#[test]
fn failed_log_fetch_retains_nonaccepted_receipt_and_partial_bytes_without_fallback() {
    use adl_public_contracts::nessus_portable_data::write_execution_after_log_fetch_failure;
    let t = tempfile::tempdir().unwrap();
    let output = t.path().join("execution.json");
    put(
        &t.path().join("request.json"),
        &json!({"requested_platform":"windows","fallback":"offer_local"}),
    );
    let partial = b"partial untrusted transfer: synthetic bytes";
    fs::write(t.path().join("logs.tar.gz"), partial).unwrap();
    for complete in [false, true] {
        put(
            &t.path().join("summary.json"),
            &json!({"failure_class":"provider_availability","cleanup":{"attempted":false,"complete":complete,"detail":"original cleanup observation"}}),
        );
        assert!(write_execution(&output, &arguments(t.path(), 255, false, "ssh")).is_err());
        write_execution_after_log_fetch_failure(&output, &arguments(t.path(), 255, false, "ssh"))
            .unwrap();
        let receipt: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        assert_eq!(receipt["outcome"], "provider_unavailable");
        assert_eq!(receipt["exit_code"], 255);
        assert_eq!(receipt["redaction_passed"], false);
        assert_eq!(receipt["fallback"]["offered"], false);
        assert_eq!(receipt["fallback"]["ran"], false);
        assert_eq!(receipt["cleanup"]["complete"], complete);
        assert_eq!(fs::read(t.path().join("logs.tar.gz")).unwrap(), partial);
    }
    let before = fs::read(&output).unwrap();
    assert!(
        write_execution_after_log_fetch_failure(&output, &arguments(t.path(), 0, true, "ssh"))
            .is_err()
    );
    assert_eq!(fs::read(&output).unwrap(), before);
}
