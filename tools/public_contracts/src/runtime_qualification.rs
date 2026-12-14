//! Offline retained five-row admission audit. Never executes providers or grants release.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};
pub fn pins() -> Result<Value> {
    Ok(serde_json::from_str(include_str!(
        "runtime_qualification_pins.json"
    ))?)
}
fn at<'a>(v: &'a Value, path: &str) -> Result<&'a Value> {
    v.pointer(path)
        .with_context(|| format!("missing_field:{path}"))
}
fn string<'a>(v: &'a Value, path: &str) -> Result<&'a str> {
    at(v, path)?
        .as_str()
        .with_context(|| format!("invalid_string:{path}"))
}
fn list<'a>(v: &'a Value, path: &str) -> Result<&'a Vec<Value>> {
    at(v, path)?
        .as_array()
        .with_context(|| format!("invalid_array:{path}"))
}
fn object<'a>(v: &'a Value, path: &str) -> Result<&'a serde_json::Map<String, Value>> {
    at(v, path)?
        .as_object()
        .with_context(|| format!("invalid_object:{path}"))
}
fn n(v: &Value, path: &str) -> Result<u64> {
    at(v, path)?
        .as_u64()
        .with_context(|| format!("invalid_integer:{path}"))
}
fn equal(v: &Value, path: &str, expected: Value, code: &str) -> Result<()> {
    ensure!(at(v, path)? == &expected, "{code}");
    Ok(())
}
fn same(a: &Value, p: &str, b: &Value, q: &str, code: &str) -> Result<()> {
    ensure!(at(a, p)? == at(b, q)?, "{code}");
    Ok(())
}
fn empty(v: &Value, path: &str, code: &str) -> Result<()> {
    ensure!(list(v, path)?.is_empty(), "{code}");
    Ok(())
}
fn strings(v: &Value, path: &str) -> Result<BTreeSet<String>> {
    list(v, path)?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .context("nonstring set member")
        })
        .collect()
}
fn hex64(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn sha(bytes: &[u8]) -> String {
    crate::archive::sha(bytes)
}
fn resolve_existing_parent(path: &Path) -> Result<PathBuf> {
    if path.exists() {
        return Ok(fs::canonicalize(path)?);
    }
    let parent = path.parent().context("invalid evidence path")?;
    Ok(resolve_existing_parent(parent)?.join(path.file_name().context("invalid evidence name")?))
}
fn contained(root: &Path, path: &str, code: &str) -> Result<PathBuf> {
    let root = fs::canonicalize(root)?;
    ensure!(
        !Path::new(path)
            .components()
            .any(|p| matches!(p, Component::ParentDir)),
        "{code}"
    );
    let resolved = resolve_existing_parent(&root.join(path))?;
    ensure!(resolved.starts_with(&root), "{code}");
    Ok(resolved)
}
pub fn checked_file(root: &Path, item: &Value, protected: bool) -> Result<Value> {
    let code = if protected {
        "protected_review_path"
    } else {
        "producer_path_outside_repository"
    };
    let path = contained(root, string(item, "/path")?, code)?;
    if protected {
        ensure!(path.is_file(), "protected_review_unavailable");
    }
    let data = fs::read(path)?;
    ensure!(
        sha(&data) == string(item, "/sha256")?,
        "{}",
        if protected {
            "protected_review_digest_mismatch"
        } else {
            "producer_artifact_digest_mismatch"
        }
    );
    Ok(serde_json::from_slice(&data)?)
}
fn member_map(members: &Value) -> Result<BTreeMap<String, String>> {
    let rows = members.as_array().context("invalid member manifest")?;
    let mut map = BTreeMap::new();
    for member in rows {
        let path = string(member, "/path")?;
        let digest = string(member, "/sha256")?;
        ensure!(
            hex64(digest) && map.insert(path.into(), digest.into()).is_none(),
            "protected_member_manifest"
        );
    }
    Ok(map)
}
pub fn archive_bytes(
    root: &Path,
    archive: &Value,
    members: Option<&Value>,
    protected: bool,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let prefix = if protected { "protected" } else { "execution" };
    let code = format!("{prefix}_archive_path");
    let path = contained(root, string(archive, "/path")?, &code)?;
    ensure!(path.is_file(), "{prefix}_archive_unavailable");
    let bytes = fs::read(path)?;
    ensure!(
        sha(&bytes) == string(archive, "/sha256")?,
        "{prefix}_archive_digest_mismatch"
    );
    let wanted = members.map(member_map).transpose()?;
    if protected {
        ensure!(
            wanted.as_ref().is_some_and(|m| !m.is_empty()),
            "protected_member_manifest"
        );
    }
    let reader = flate2::read::GzDecoder::new(bytes.as_slice());
    let mut tar = tar::Archive::new(reader);
    let mut result = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut files = 0;
    for entry in tar.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        files += 1;
        let name = entry.path()?.to_str().context("nonUTF8 member")?.to_owned();
        ensure!(seen.insert(name.clone()), "duplicate_archive_member");
        if wanted.as_ref().is_some_and(|m| !m.contains_key(&name)) {
            continue;
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;
        if let Some(wanted) = &wanted {
            ensure!(
                sha(&data) == wanted[&name],
                "{prefix}_member_digest_mismatch"
            );
        }
        result.insert(name, data);
    }
    if let Some(count) = archive.get("file_count") {
        ensure!(
            count.as_u64() == Some(files),
            "execution_archive_file_count"
        );
    }
    if let Some(wanted) = wanted {
        ensure!(result.keys().eq(wanted.keys()), "{prefix}_member_missing");
    }
    Ok(result)
}
fn protected_json(root: &Path, row: &Value) -> Result<BTreeMap<String, Value>> {
    archive_bytes(
        root,
        at(row, "/protected_archive")?,
        Some(at(row, "/protected_members")?),
        true,
    )?
    .into_iter()
    .map(|(k, v)| Ok((k, serde_json::from_slice(&v)?)))
    .collect()
}
fn suffix<'a>(values: &'a BTreeMap<String, Value>, ending: &str) -> Result<&'a Value> {
    values
        .iter()
        .find(|(k, _)| k.ends_with(ending))
        .map(|(_, v)| v)
        .context(format!("missing protected member:{ending}"))
}
fn review(
    row: &Value,
    digests: &BTreeSet<String>,
    receipt: &Value,
    evidence: &[u8],
    expected: &Value,
) -> Result<()> {
    let review = at(row, "/independent_review")?;
    equal(
        review,
        "/result",
        json!("pass"),
        "independent_review_missing",
    )?;
    equal(
        review,
        "/independent",
        json!(true),
        "independent_review_missing",
    )?;
    ensure!(
        at(review, "/reviewer")? != at(review, "/producer_author")?,
        "self_authored_approval"
    );
    same(
        review,
        "/candidate_revision",
        row,
        "/producer_revision",
        "review_revision_mismatch",
    )?;
    empty(review, "/unresolved_findings", "unresolved_review_findings")?;
    ensure!(
        &strings(review, "/artifact_sha256s")? == digests,
        "review_artifact_scope_mismatch"
    );
    equal(
        receipt,
        "/schema",
        json!("csdlc.v3.typed_review_receipt.v1"),
        "typed_review_receipt_identity",
    )?;
    same(
        receipt,
        "/issue",
        row,
        "/producer_issue",
        "typed_review_receipt_identity",
    )?;
    for field in ["/reviewed_revision", "/expected_head_sha"] {
        same(
            receipt,
            field,
            row,
            "/producer_revision",
            "typed_review_receipt_identity",
        )?;
    }
    same(
        receipt,
        "/reviewer",
        review,
        "/reviewer",
        "typed_review_receipt_independence",
    )?;
    same(
        receipt,
        "/implementer",
        review,
        "/producer_author",
        "typed_review_receipt_independence",
    )?;
    ensure!(
        at(receipt, "/reviewer")? != at(receipt, "/implementer")?,
        "typed_review_receipt_independence"
    );
    ensure!(
        sha(evidence) == string(row, "/review_evidence/sha256")?
            && sha(evidence) == string(expected, "/review_evidence")?,
        "review_evidence_digest_mismatch"
    );
    same(
        receipt,
        "/evidence_digest",
        row,
        "/review_evidence/receipt_evidence_digest",
        "typed_review_evidence_digest_mismatch",
    )?;
    same(
        receipt,
        "/evidence_digest",
        expected,
        "/receipt_evidence_digest",
        "typed_review_evidence_digest_mismatch",
    )?;
    Ok(())
}
fn inventory(data: &Value, archives: &Value, root: &Path, pins: &Value) -> Result<()> {
    equal(
        data,
        "/schema",
        json!("adl.revision_validation_comparison.v1"),
        "inventory_schema",
    )?;
    for label in ["baseline", "candidate"] {
        equal(
            data,
            &format!("/{label}_counts/test_bodies_run"),
            json!(0),
            "inventory_profile_changed",
        )?;
        equal(
            data,
            &format!("/{label}_counts/registered_targets"),
            json!(33),
            "inventory_denominator",
        )?;
    }
    ensure!(
        n(data, "/candidate_counts/enumerated_cases")?
            .checked_sub(n(data, "/baseline_counts/enumerated_cases")?)
            == Some(4)
            && list(data, "/cases_added")?.len() == 4,
        "inventory_measurement"
    );
    for path in ["/cases_removed", "/targets_added", "/targets_removed"] {
        empty(data, path, "inventory_measurement")?;
    }
    let mut observed = serde_json::Map::new();
    for item in archives
        .as_array()
        .context("invalid inventory archive list")?
    {
        let mut fields = object(item, "")?.clone();
        let label = fields.remove("label").context("missing archive label")?;
        ensure!(
            observed
                .insert(text_value(&label)?.into(), Value::Object(fields))
                .is_none(),
            "inventory_execution_archive_set"
        );
    }
    ensure!(
        Value::Object(observed) == pins["expected_inventory_archives"],
        "inventory_execution_archive_set"
    );
    for item in archives.as_array().unwrap() {
        let raw = archive_bytes(root, item, None, false)?;
        let bytes = raw
            .get("inventory.json")
            .context("inventory_execution_record_missing")?;
        ensure!(
            sha(bytes) == string(item, "/inventory_sha256")?,
            "inventory_execution_record_digest"
        );
        let loaded: Value = serde_json::from_slice(bytes)?;
        equal(
            &loaded,
            "/schema",
            json!("adl.revision_validation_inventory.v1"),
            "inventory_execution_outcomes",
        )?;
        equal(
            &loaded,
            "/status",
            json!("complete"),
            "inventory_execution_outcomes",
        )?;
        empty(&loaded, "/failures", "inventory_execution_outcomes")?;
        equal(
            &loaded,
            "/profile",
            pins["inventory_profile"].clone(),
            "inventory_execution_outcomes",
        )?;
        for command in list(&loaded, "/commands")? {
            equal(
                command,
                "/exit_code",
                json!(0),
                "inventory_execution_outcomes",
            )?;
        }
        same(
            &loaded,
            "/counts",
            data,
            &format!("/{}_counts", string(item, "/label")?),
            "inventory_execution_cross_link",
        )?;
    }
    Ok(())
}
fn text_value(v: &Value) -> Result<&str> {
    v.as_str().context("expected string")
}
fn all_equal(v: &Value, paths: &[&str], expected: Value, code: &str) -> Result<()> {
    for path in paths {
        equal(v, path, expected.clone(), code)?;
    }
    Ok(())
}
fn collection_len(v: &Value, path: &str) -> Result<usize> {
    match at(v, path)? {
        Value::Array(v) => Ok(v.len()),
        Value::Object(v) => Ok(v.len()),
        _ => anyhow::bail!("invalid collection:{path}"),
    }
}
fn resident(data: &Value, protected: &BTreeMap<String, Value>) -> Result<()> {
    let positive = at(data, "/positive")?;
    equal(
        data,
        "/execution_profile/authorization",
        json!("operator-approved bounded local production-provider qualification"),
        "resident_execution_profile",
    )?;
    equal(
        data,
        "/execution_profile/remote_or_paid_calls",
        json!(0),
        "resident_execution_profile",
    )?;
    equal(
        data,
        "/execution_profile/task_owned_service_stopped",
        json!(true),
        "resident_execution_profile",
    )?;
    equal(
        data,
        "/execution_profile/ollama_url",
        json!("loopback task-owned port 11436"),
        "resident_execution_profile",
    )?;
    equal(data, "/issue", json!(900), "resident_role_denominator")?;
    all_equal(
        positive,
        &[
            "/resident_count",
            "/distinct_role_count",
            "/distinct_workload_view_count",
        ],
        json!(6),
        "resident_role_denominator",
    )?;
    all_equal(
        positive,
        &[
            "/pre_workloads_executed",
            "/post_restore_workloads_executed",
        ],
        json!(6),
        "resident_workload_outcomes",
    )?;
    equal(
        positive,
        "/workload_execution_count",
        json!(12),
        "resident_workload_outcomes",
    )?;
    let bindings = object(positive, "/role_workload_bindings")?;
    ensure!(bindings.len() == 6, "resident_workload_outcomes");
    let views = bindings
        .values()
        .map(|v| Ok(string(v, "/pre_view")?.to_owned()))
        .collect::<Result<BTreeSet<_>>>()?;
    ensure!(views.len() == 6, "resident_workload_substitution");
    let receipt = suffix(protected, "/qualification-receipt.json")?;
    let negatives = suffix(protected, "/continuity-negatives/summary.json")?;
    let dehydration = suffix(protected, "/continuity-uts/dehydration.json")?;
    let restore = suffix(protected, "/continuity-uts/restore.json")?;
    let completion = suffix(protected, "/runtime-state/restore-receipt.json")?;
    let state = suffix(protected, "/uts-state.json")?;
    equal(receipt, "/status", json!("passed"), "resident_continuity")?;
    equal(receipt, "/resident_count", json!(6), "resident_continuity")?;
    equal(
        receipt,
        "/continuation_verified",
        json!(true),
        "resident_continuity",
    )?;
    ensure!(
        n(negatives, "/scenario_count")? >= 7,
        "resident_negative_outcomes"
    );
    all_equal(
        negatives,
        &["/all_restore_denied", "/all_no_inappropriate_effect"],
        json!(true),
        "resident_negative_outcomes",
    )?;
    for path in [
        "/dehydration_receipt_sha256",
        "/restore_receipt_sha256",
        "/completion_receipt_sha256",
        "/completed_uts_state_sha256",
    ] {
        same(receipt, path, positive, path, "resident_receipt_cross_link")?;
    }
    for population in [dehydration, restore, completion] {
        all_equal(
            population,
            &["/resident_count", "/capsule_count"],
            json!(6),
            "resident_population_cross_link",
        )?;
        same(
            population,
            "/population_sha256",
            positive,
            "/signed_population_sha256",
            "resident_population_cross_link",
        )?;
    }
    equal(
        state,
        "/resident_count",
        json!(6),
        "resident_uts_state_cross_link",
    )?;
    ensure!(
        collection_len(state, "/residents")? == 6,
        "resident_uts_state_cross_link"
    );
    equal(
        state,
        "/all_pending_empty",
        json!(true),
        "resident_uts_state_cross_link",
    )?;
    equal(
        state,
        "/phase",
        json!("post_complete"),
        "resident_uts_state_cross_link",
    )?;
    same(
        state,
        "/plan_sha256",
        positive,
        "/materialized_plan_sha256",
        "resident_uts_state_cross_link",
    )?;
    same(
        state,
        "/restore_receipt_sha256",
        positive,
        "/restore_receipt_sha256",
        "resident_uts_state_cross_link",
    )?;
    let residents = list(receipt, "/residents")?;
    ensure!(residents.len() == 6, "resident_execution_provenance");
    for resident in residents {
        all_equal(
            resident,
            &["/pre_agent_test_outcome", "/post_agent_test_outcome"],
            json!("executed"),
            "resident_execution_provenance",
        )?;
        same(
            resident,
            "/producer/source_revision",
            positive,
            "/producer_source_revision",
            "resident_execution_provenance",
        )?;
    }
    let scenarios = list(negatives, "/scenarios")?
        .iter()
        .map(|v| Ok(string(v, "/scenario")?.to_owned()))
        .collect::<Result<BTreeSet<_>>>()?;
    ensure!(
        scenarios
            == [
                "changed_signature",
                "changed_payload",
                "removed_resident",
                "substituted_provider",
                "substituted_configuration",
                "substituted_lineage",
                "stale_snapshot"
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        "resident_negative_scenario_identity"
    );
    Ok(())
}
fn provider(data: &Value, protected: &BTreeMap<String, Value>) -> Result<()> {
    equal(
        data,
        "/schema",
        json!("adl.issue901.runtime_provider_recovery.v1"),
        "provider_schema",
    )?;
    same(
        data,
        "/runtime_identity",
        data,
        "/runtime_identity_after",
        "runtime_identity_changed",
    )?;
    equal(data, "/paid_calls", json!(0), "provider_execution_count")?;
    equal(
        data,
        "/proxy_request_count",
        json!(3),
        "provider_execution_count",
    )?;
    ensure!(
        object(data, "/scenarios")?
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            == ["loss", "recovery", "interruption"].into_iter().collect(),
        "provider_scenario_denominator"
    );
    for (path, value) in [
        ("/scenarios/loss/terminal/status", json!("failed")),
        ("/scenarios/loss/terminal/reply_present", json!(false)),
        ("/scenarios/recovery/terminal/status", json!("delivered")),
        (
            "/scenarios/recovery/terminal/correlation_matched",
            json!(true),
        ),
        ("/scenarios/interruption/session_interrupted", json!(true)),
    ] {
        equal(data, path, value, "provider_scenario_outcomes")?;
    }
    equal(
        data,
        "/validation/status",
        json!("passed"),
        "provider_validation",
    )?;
    empty(data, "/validation/errors", "provider_validation")?;
    for value in object(data, "/raw_artifacts")?.values() {
        ensure!(hex64(text_value(value)?), "provider_raw_digest");
    }
    let observations = suffix(protected, "/runtime-observations.json")?;
    let checkpoint = suffix(protected, "/checkpoint.json")?;
    let proxy = suffix(protected, "/proxy-requests.json")?;
    let install = suffix(protected, "/receipt.json")?;
    same(
        observations,
        "/source_revision",
        install,
        "/source_revision",
        "provider_runtime_cross_link",
    )?;
    same(
        observations,
        "/source_revision",
        data,
        "/source_revision",
        "provider_runtime_cross_link",
    )?;
    same(
        observations,
        "/runtime_identity",
        observations,
        "/runtime_identity_after",
        "provider_runtime_cross_link",
    )?;
    same(
        observations,
        "/runtime_identity",
        data,
        "/runtime_identity",
        "provider_runtime_cross_link",
    )?;
    same(
        observations,
        "/scenarios",
        data,
        "/scenarios",
        "provider_runtime_cross_link",
    )?;
    equal(
        checkpoint,
        "/schema",
        json!("adl.runtime_v3.agent_checkpoint.v1"),
        "provider_checkpoint_cross_link",
    )?;
    same(
        checkpoint,
        "/checkpoint_digest",
        data,
        "/checkpoint/binding/checkpoint_digest",
        "provider_checkpoint_cross_link",
    )?;
    let proxy = proxy.as_array().context("provider_proxy_cross_link")?;
    let declared = list(data, "/proxy_requests")?;
    ensure!(
        proxy.len() as u64 == n(data, "/proxy_request_count")? && proxy.len() == declared.len(),
        "provider_proxy_cross_link"
    );
    for (actual, expected) in proxy.iter().zip(declared) {
        for key in ["/request_id", "/body_sha256"] {
            same(actual, key, expected, key, "provider_proxy_cross_link")?;
        }
    }
    equal(
        install,
        "/schema",
        json!("adl.runtime_v3.install_generation.v1"),
        "provider_install_provenance",
    )?;
    ensure!(
        object(install, "/artifacts")?
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            == ["csm", "guardian", "kernel"].into_iter().collect(),
        "provider_install_provenance"
    );
    let execution = suffix(protected, "/live-run-09/execution-observations.json")?;
    let request = suffix(protected, "/timeout-request.json")?;
    let result = suffix(protected, "/timeout-result.json")?;
    let timeout = at(execution, "/scenarios/timeout")?;
    equal(
        data,
        "/timeout_evidence_scope",
        json!("standalone_adapter_retained"),
        "provider_timeout_observations",
    )?;
    equal(
        execution,
        "/schema",
        json!("adl.issue901.execution_observations.v1"),
        "provider_timeout_observations",
    )?;
    for (path, value) in [
        ("/request_ref", json!("timeout-request.json")),
        ("/result_ref", json!("timeout-result.json")),
        ("/request_id", json!("issue901-timeout")),
        ("/generate_forwarded", json!(true)),
    ] {
        equal(timeout, path, value, "provider_timeout_observations")?;
    }
    for key in ["/run_id", "/request_id"] {
        same(
            request,
            key,
            timeout,
            "/request_id",
            "provider_timeout_deadline_binding",
        )?;
    }
    equal(
        request,
        "/attempt_policy/max_attempts",
        json!(1),
        "provider_timeout_deadline_binding",
    )?;
    equal(
        request,
        "/attempt_policy/timeout_ms",
        json!(150),
        "provider_timeout_deadline_binding",
    )?;
    equal(
        timeout,
        "/timeout_ms",
        json!(150),
        "provider_timeout_deadline_binding",
    )?;
    equal(
        result,
        "/schema_version",
        json!("provider_communication.v1"),
        "provider_timeout_outcomes",
    )?;
    same(
        result,
        "/request_id",
        timeout,
        "/request_id",
        "provider_timeout_outcomes",
    )?;
    equal(
        result,
        "/final_status",
        json!("failed"),
        "provider_timeout_outcomes",
    )?;
    equal(
        result,
        "/failure/kind",
        json!("provider_timeout"),
        "provider_timeout_outcomes",
    )?;
    let attempts = list(result, "/attempts")?;
    ensure!(attempts.len() == 1, "provider_timeout_outcomes");
    equal(
        &attempts[0],
        "/status",
        json!("timeout"),
        "provider_timeout_outcomes",
    )?;
    equal(
        &attempts[0],
        "/failure/kind",
        json!("provider_timeout"),
        "provider_timeout_outcomes",
    )?;
    same(
        &attempts[0],
        "/duration_ms",
        result,
        "/duration_ms",
        "provider_timeout_outcomes",
    )?;
    ensure!(
        n(result, "/duration_ms")? >= n(timeout, "/timeout_ms")?
            && n(timeout, "/wall_elapsed_ms")? >= n(result, "/duration_ms")?,
        "provider_timeout_outcomes"
    );
    equal(
        data,
        "/registered_provider",
        json!({"provider":"openai-compatible","model":"gemma:2b","adapter":"http"}),
        "provider_execution_profile",
    )?;
    Ok(())
}
fn byte_lines(bytes: &[u8]) -> usize {
    let mut lines = 0;
    let mut i = 0;
    let mut start = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' || bytes[i] == b'\n' {
            lines += 1;
            if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    lines + usize::from(start < bytes.len())
}
fn runtime(
    data: &Value,
    archive: &Value,
    members: &Value,
    root: &Path,
    pins: &Value,
) -> Result<()> {
    for (path, value) in [
        ("/issue", json!(852)),
        ("/ingress_tests_passed", json!(7)),
        ("/wss_tests_passed", json!(1)),
    ] {
        equal(data, path, value, "runtime_scenario_denominator")?;
    }
    all_equal(
        data,
        &["/stdout_stderr_separation", "/diff_check", "/fmt"],
        json!("passed"),
        "runtime_authenticity_outcomes",
    )?;
    equal(
        data,
        "/private_error_canary_absent_from_stderr",
        json!(true),
        "runtime_authenticity_outcomes",
    )?;
    let artifacts = object(data, "/artifacts")?;
    ensure!(artifacts.len() == 6, "runtime_artifact_digests");
    for artifact in artifacts.values() {
        ensure!(
            hex64(string(artifact, "/sha256")?),
            "runtime_artifact_digests"
        );
    }
    equal(
        data,
        "/scope",
        json!(
            "local runtime regression; production ingress and authenticated WSS with test executor"
        ),
        "runtime_execution_profile",
    )?;
    ensure!(
        archive == &pins["expected_runtime_archive"],
        "runtime_execution_archive_identity"
    );
    let raw = archive_bytes(root, archive, Some(members), false)?;
    let declared = artifacts
        .iter()
        .map(|(k, v)| {
            Ok((
                format!(".csdlc/evidence/852/{k}"),
                string(v, "/sha256")?.to_owned(),
            ))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    ensure!(
        member_map(members)? == declared && raw.keys().eq(declared.keys()),
        "runtime_execution_member_set"
    );
    let contains = |name: &str, needle: &[u8]| -> Result<bool> {
        Ok(raw
            .get(name)
            .context("runtime_execution_member_set")?
            .windows(needle.len())
            .any(|w| w == needle))
    };
    ensure!(
        contains(
            ".csdlc/evidence/852/wss-final.stdout",
            b"test result: ok. 1 passed"
        )? && contains(
            ".csdlc/evidence/852/ingress-tests.stdout",
            b"test result: ok. 7 passed"
        )? && byte_lines(
            raw.get(".csdlc/evidence/852/lib-tests-list.txt")
                .context("runtime_execution_member_set")?
        ) as u64
            >= n(data, "/library_enumerated")?
            && byte_lines(
                raw.get(".csdlc/evidence/852/governed-list.stdout")
                    .context("runtime_execution_member_set")?
            ) as u64
                >= n(data, "/governed_operations_enumerated_not_executed")?,
        "runtime_execution_outcomes"
    );
    Ok(())
}
fn row(row: &Value, root: &Path, protected_root: &Path, pins: &Value) -> Result<()> {
    let criterion = string(row, "/criterion_id")?;
    let declaration = &pins["criteria"][criterion];
    ensure!(
        at(row, "/criterion_text")? == &declaration[0]
            && sha(text_value(&declaration[0])?.as_bytes()) == text_value(&declaration[1])?
            && at(row, "/criterion_digest")? == &declaration[1],
        "criterion_identity"
    );
    ensure!(
        at(row, "/canonical_source_issue")? == &declaration[2]
            && at(row, "/canonical_source_revision")? == &pins["canonical_source_revision"],
        "criterion_source_revision"
    );
    ensure!(
        at(row, "/producer_issue")? == &declaration[3],
        "cross_criterion_substitution"
    );
    let issue = n(row, "/producer_issue")?;
    let id = issue.to_string();
    let producer = &pins["producers"][&id];
    ensure!(
        at(row, "/producer_pr")? == &producer[0] && at(row, "/producer_revision")? == &producer[1],
        "producer_revision"
    );
    equal(
        row,
        "/execution_profile",
        pins["expected_profiles"][criterion].clone(),
        "execution_profile_mismatch",
    )?;
    equal(
        row,
        "/required_scenarios",
        pins["expected_scenarios"][criterion].clone(),
        "required_scenarios_mismatch",
    )?;
    let expected = &pins["expected_artifacts"][&id];
    ensure!(
        at(row, "/producer_artifact/sha256")? == at(expected, "/producer")?
            && at(row, "/review_receipt/sha256")? == at(expected, "/review")?,
        "canonical_artifact_identity"
    );
    if let Some(archive) = expected.get("archive") {
        equal(
            row,
            "/protected_archive/sha256",
            archive.clone(),
            "canonical_artifact_identity",
        )?;
        let map = member_map(at(row, "/protected_members")?)?;
        ensure!(
            serde_json::to_value(map)? == pins["expected_members"][&id],
            "protected_member_set"
        );
    }
    let primary = checked_file(root, at(row, "/producer_artifact")?, false)?;
    let mut digests = BTreeSet::from([string(row, "/producer_artifact/sha256")?.to_owned()]);
    if issue == 899 {
        for item in list(row, "/execution_archives")? {
            digests.insert(string(item, "/sha256")?.into());
            digests.insert(string(item, "/inventory_sha256")?.into());
        }
    }
    if issue == 852 {
        digests.insert(string(row, "/execution_archive/sha256")?.into());
        for item in list(row, "/execution_members")? {
            digests.insert(string(item, "/sha256")?.into());
        }
    }
    let protected = if row.get("protected_archive").is_some_and(|a| !a.is_null()) {
        let loaded = protected_json(protected_root, row)?;
        digests.insert(string(row, "/protected_archive/sha256")?.into());
        for item in list(row, "/protected_members")? {
            digests.insert(string(item, "/sha256")?.into());
        }
        loaded
    } else {
        BTreeMap::new()
    };
    let receipt = checked_file(protected_root, at(row, "/review_receipt")?, true)?;
    let path = contained(
        protected_root,
        string(row, "/review_evidence/path")?,
        "protected_review_evidence_path",
    )?;
    ensure!(path.is_file(), "protected_review_evidence_unavailable");
    let evidence = fs::read(path)?;
    digests.insert(string(row, "/review_receipt/sha256")?.into());
    digests.insert(string(row, "/review_evidence/sha256")?.into());
    review(row, &digests, &receipt, &evidence, expected)?;
    match issue {
        899 => inventory(&primary, at(row, "/execution_archives")?, root, pins)?,
        900 => resident(&primary, &protected)?,
        901 => provider(&primary, &protected)?,
        852 => runtime(
            &primary,
            at(row, "/execution_archive")?,
            at(row, "/execution_members")?,
            root,
            pins,
        )?,
        _ => anyhow::bail!("cross_criterion_substitution"),
    };
    Ok(())
}
#[derive(Debug)]
pub struct Failure {
    pub code: String,
    pub criterion: Option<String>,
    pub completed: Vec<Value>,
}
fn global(manifest: &Value, pins: &Value) -> Result<()> {
    equal(
        manifest,
        "/schema",
        json!("adl.v0922.runtime_criterion_evidence.v1"),
        "manifest_schema",
    )?;
    equal(
        manifest,
        "/release_authorized",
        json!(false),
        "release_authority_boundary",
    )?;
    equal(
        manifest,
        "/residual_risks",
        pins["expected_risks"].clone(),
        "residual_risk_boundary",
    )?;
    equal(
        manifest,
        "/historical_boundary",
        json!({"historical_consumers":[522,833],"original_findings":19,"cloud_control_gaps":5,"execution_proof_gaps":2,"original_findings_newly_proved":false}),
        "historical_boundary",
    )?;
    let rows = list(manifest, "/rows")?;
    let observed = rows
        .iter()
        .map(|r| Ok(string(r, "/criterion_id")?.to_owned()))
        .collect::<Result<BTreeSet<_>>>()?;
    ensure!(
        rows.len() == 5 && observed == strings(pins, "/criterion_order")?,
        "five_row_denominator"
    );
    Ok(())
}
/// Explicit pin input supports isolated tests; the CLI always supplies compiled production pins.
pub fn validate(
    manifest: &Value,
    root: &Path,
    protected: &Path,
    pins: &Value,
) -> std::result::Result<Value, Failure> {
    if let Err(error) = global(manifest, pins) {
        return Err(Failure {
            code: format!("{error:#}"),
            criterion: None,
            completed: vec![],
        });
    }
    let mut completed = Vec::new();
    for candidate in manifest["rows"].as_array().unwrap() {
        let criterion = candidate["criterion_id"].as_str().unwrap();
        if let Err(error) = row(candidate, root, protected, pins) {
            return Err(Failure {
                code: format!("{error:#}"),
                criterion: Some(criterion.into()),
                completed,
            });
        }
        completed.push(json!({"criterion_id":criterion,"status":"pass","producer_issue":candidate["producer_issue"]}));
    }
    Ok(
        json!({"status":"passed","complete":5,"excluded":0,"missing":0,"rows":completed,"historical_boundary":manifest["historical_boundary"],"residual_risks":manifest["residual_risks"],"release_authorized":false}),
    )
}
pub fn failure_report(failure: &Failure, pins: &Value) -> Value {
    let mut rows = Vec::new();
    for criterion in pins["criterion_order"].as_array().unwrap() {
        if let Some(completed) = failure
            .completed
            .iter()
            .find(|r| r["criterion_id"] == *criterion)
        {
            rows.push(completed.clone());
        } else {
            rows.push(json!({"criterion_id":criterion,"status":if failure.criterion.as_deref()==criterion.as_str(){"fail"}else{"not-proven"}}));
        }
    }
    json!({"status":"blocked","error":failure.code,"complete":rows.iter().filter(|r|r["status"]=="pass").count(),"excluded":0,"missing":rows.iter().filter(|r|r["status"]=="not-proven").count(),"rows":rows,"residual_risks":pins["expected_risks"],"release_authorized":false})
}
pub fn cli(args: &[String]) -> Result<i32> {
    let usage = || {
        crate::pr_stack::Usage("usage: runtime-qualification [--manifest JSON] [--repository-root DIRECTORY] [--protected-root DIRECTORY]".into())
    };
    let mut manifest = crate::root()
        .join("docs/milestones/v0.92.2/evidence/qual-evidence-902/qualification-manifest.json");
    let mut root = crate::root();
    let mut protected = None;
    let mut i = 0;
    let args: Vec<String> = args
        .iter()
        .flat_map(|a| match a.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![a.clone()],
        })
        .collect();
    while i < args.len() {
        if args[i] == "--help" || args[i] == "-h" {
            println!("{}", usage());
            return Ok(0);
        }
        let value = args.get(i + 1).ok_or_else(usage)?;
        match args[i].as_str() {
            "--manifest" => manifest = value.into(),
            "--repository-root" => root = value.into(),
            "--protected-root" => protected = Some(PathBuf::from(value)),
            _ => return Err(usage().into()),
        };
        i += 2;
    }
    let protected = protected.unwrap_or_else(|| root.join(".git/csdlc-v3/local"));
    let pins = pins()?;
    let result = fs::read(manifest)
        .map_err(anyhow::Error::from)
        .and_then(|data| Ok(serde_json::from_slice::<Value>(&data)?))
        .map_err(|error| Failure {
            code: format!("{error:#}"),
            criterion: None,
            completed: vec![],
        })
        .and_then(|manifest| validate(&manifest, &root, &protected, &pins));
    match result {
        Ok(value) => {
            println!("{}", serde_json::to_string_pretty(&value)?);
            Ok(0)
        }
        Err(failure) => {
            println!("{}", failure_report(&failure, &pins));
            Ok(1)
        }
    }
}
