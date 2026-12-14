//! Offline retained #5039 proof audit. Does not contact AWS or execute a bridge.
use anyhow::{bail, Context, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::{fs, path::Path};
pub const ROUTES: &[&str] = &[
    "status",
    "health",
    "ready",
    "metrics",
    "events",
    "chronosense",
    "weather",
    "shepherd",
    "cav",
    "curiosity",
    "acip",
    "freedom-gate",
    "reasoning",
    "api-gateway-bridge",
    "constructability",
    "persistence",
];
fn equal(v: &Value, path: &str, expected: Value) -> Result<()> {
    if v.pointer(path) != Some(&expected) {
        bail!("{path} mismatch");
    }
    Ok(())
}
fn hash(v: &Value, path: &str) -> Result<()> {
    if v.pointer(path)
        .and_then(Value::as_str)
        .filter(|s| s.chars().count() == 16)
        .is_none()
    {
        bail!("{path} must be a 16-character hash");
    }
    Ok(())
}
fn list<'a>(v: &'a Value, path: &str) -> Result<&'a Vec<Value>> {
    v.pointer(path)
        .and_then(Value::as_array)
        .with_context(|| format!("{path} must be a list"))
}
fn contains(v: &Value, path: &str, value: &str) -> Result<()> {
    if !list(v, path)?.contains(&json!(value)) {
        bail!("{path} missing {value}");
    }
    Ok(())
}
fn redact(text: &str, api_id: bool) -> Result<()> {
    for pattern in [
        r"\b\d{12}\b",
        r"execute-api\.",
        "Authorization:",
        "Bearer ",
        "AKIA",
        "ASIA",
        "aws_secret",
        "arn:aws:",
        r"\b[0-9a-f]{64}\b",
    ] {
        if Regex::new(&format!("(?i){pattern}"))?.is_match(text) {
            bail!("forbidden unredacted pattern: {pattern}");
        }
    }
    if api_id && Regex::new(r"\bapi-[A-Za-z0-9]{8,}\b")?.is_match(text) {
        bail!("forbidden unredacted API Gateway id");
    }
    Ok(())
}
pub fn audit(path: &Path) -> Result<()> {
    let text = fs::read_to_string(path)?;
    let v: Value = serde_json::from_str(&text)?;
    for (path, expected) in [
        ("/schema", json!("adl.csm.api_gateway_bridge_proof.v1")),
        ("/issue", json!(5039)),
        ("/status", json!("bounded_smoke")),
        ("/aws_profile", json!("agent-logic-admin")),
        ("/aws_region", json!("us-west-2")),
        (
            "/polis_ingress/ingress_model",
            json!("one_api_gateway_api_per_polis"),
        ),
        (
            "/polis_ingress/route_target",
            json!("authorized_api_gateway_to_csm_loopback_runtime_api"),
        ),
        ("/polis_ingress/per_polis_api", json!(true)),
        ("/polis_ingress/runtime_identity_verified", json!(true)),
        ("/bridge/endpoint", json!("/api-gateway-bridge")),
        ("/bridge/http_status", json!(200)),
        (
            "/bridge/response_schema",
            json!("adl.csm.runtime_api.api_gateway_bridge.v1"),
        ),
        ("/bridge/runtime_owner", json!("csm")),
        (
            "/bridge/redacted_payload_ref",
            json!("redacted_api_gateway_bridge_payload.json"),
        ),
        (
            "/observability/cloudwatch_correlation_observed",
            json!(true),
        ),
        (
            "/event_schema/schema",
            json!("adl.csm.api_gateway_bridge.event.v1"),
        ),
        (
            "/negative_case_policy/missing_token",
            json!("api_gateway_authorization_denied"),
        ),
        (
            "/live_negative_cases/missing_token",
            json!("api_gateway_authorization_denied"),
        ),
        (
            "/live_negative_cases/malformed_request",
            json!("api_gateway_malformed_request"),
        ),
        (
            "/live_negative_cases/malformed_request_error_class",
            json!("api_gateway_malformed_request"),
        ),
        ("/live_negative_cases/raw_error_recorded", json!(false)),
        (
            "/live_route_probes/default_route_is_not_substituted",
            json!(true),
        ),
        (
            "/local_csm_api_policy/embedded_daemon_api",
            json!("loopback_only"),
        ),
        (
            "/local_csm_api_policy/runtime_api_path",
            json!("/api-gateway-bridge"),
        ),
        (
            "/local_csm_api_policy/direct_public_daemon_bind",
            json!(false),
        ),
        ("/local_csm_api_policy/per_polis_api_gateway", json!(true)),
    ] {
        equal(&v, path, expected)?;
    }
    for path in [
        "/aws_account_hash",
        "/polis_ingress/polis_id_hash",
        "/api_gateway/selected_api_id_hash",
        "/api_gateway/selected_api_name_hash",
        "/api_gateway/selected_stage_name_hash",
        "/observability/cloudwatch_log_group_hash",
        "/observability/eventbridge_bus_hash",
    ] {
        hash(&v, path)?;
    }
    if v["aws_account_hash"]
        .as_str()
        .unwrap()
        .chars()
        .all(|c| c.is_numeric())
    {
        bail!("account hash must not be numeric");
    }
    for path in [
        "/api_gateway/api_count",
        "/api_gateway/route_target_count",
        "/api_gateway/integration_count",
        "/observability/cloudwatch_event_count",
        "/observability/eventbridge_rule_count",
    ] {
        if v.pointer(path)
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)
            .is_none()
        {
            bail!("{path} must be a positive integer");
        }
    }
    if !["HTTP", "REST", "WEBSOCKET"].contains(
        &v["api_gateway"]["selected_protocol_type"]
            .as_str()
            .unwrap_or(""),
    ) {
        bail!("unknown API Gateway protocol");
    }
    for route in ROUTES {
        contains(
            &v,
            "/api_gateway/supported_route_keys",
            &format!("GET /{route}"),
        )?;
    }
    if list(&v, "/api_gateway/supported_route_keys")?.contains(&json!("$default")) {
        bail!("default route must not substitute named routes");
    }
    for route in [
        "acip",
        "persistence",
        "chronosense",
        "weather",
        "freedom-gate",
        "reasoning",
        "cav",
        "constructability",
    ] {
        contains(
            &v,
            "/api_gateway/planned_route_keys",
            &format!("GET /{route}"),
        )?;
    }
    if list(&v, "/api_gateway/planned_route_keys")?.contains(&json!("GET /acip/ws")) {
        bail!("inactive /acip/ws routing claimed");
    }
    let targets = list(&v, "/api_gateway/integration_target_hashes")?;
    if targets.is_empty()
        || targets
            .iter()
            .any(|t| t.as_str().map(|s| s.chars().count() != 16).unwrap_or(true))
    {
        bail!("integration targets must be nonempty 16-character hashes");
    }
    if !Regex::new(r"^csm-5039-[0-9a-f]{16}$")?
        .is_match(v["bridge"]["correlation_id"].as_str().unwrap_or(""))
    {
        bail!("invalid correlation id");
    }
    for kind in [
        "success",
        "denied",
        "throttled",
        "malformed_request",
        "upstream_failure",
        "degraded_csm_state",
    ] {
        contains(&v, "/event_schema/event_kinds", kind)?;
    }
    for path in [
        "/live_negative_cases/missing_token_http_status",
        "/live_negative_cases/malformed_request_http_status",
    ] {
        if !matches!(v.pointer(path).and_then(Value::as_u64), Some(401 | 403)) {
            bail!("{path} must be 401 or 403");
        }
    }
    let routes: Vec<Value> = ROUTES.iter().map(|s| json!(format!("GET /{s}"))).collect();
    if list(&v, "/live_route_probes/required_routes")? != &routes {
        bail!("required routes differ from authority");
    }
    if !list(&v, "/live_route_probes/missing")?.is_empty() {
        bail!("missing live route probes");
    }
    let probed = list(&v, "/live_route_probes/probed")?;
    for route in &routes {
        if !probed.iter().any(|p| p.get("route") == Some(route)) {
            bail!("missing route probe {route}");
        }
    }
    equal(
        &v,
        "/local_csm_api_policy/polis_id_hash",
        v["polis_ingress"]["polis_id_hash"].clone(),
    )?;
    for key in [
        "raw_account_id_recorded",
        "raw_api_id_recorded",
        "raw_invoke_url_recorded",
        "raw_authorization_material_recorded",
        "credentials_recorded",
    ] {
        equal(&v, &format!("/redaction/{key}"), json!(false))?;
    }
    redact(&text, true)?;
    let payload =
        fs::read_to_string(path.with_file_name("redacted_api_gateway_bridge_payload.json"))?;
    redact(&payload, false)?;
    Ok(())
}
