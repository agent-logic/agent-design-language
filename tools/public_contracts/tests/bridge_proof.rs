//! PVF: offline synthetic summary mutations; no AWS or Runtime invocation.
use adl_public_contracts::bridge_proof::{audit, ROUTES};
use serde_json::{json, Value};
use std::fs;
fn valid() -> Value {
    let hash = "abcdefghijklmnop";
    let routes: Vec<String> = ROUTES.iter().map(|r| format!("GET /{r}")).collect();
    json!({"schema":"adl.csm.api_gateway_bridge_proof.v1","issue":5039,"status":"bounded_smoke","aws_profile":"agent-logic-admin","aws_region":"us-west-2","aws_account_hash":hash,
    "polis_ingress":{"polis_id_hash":hash,"ingress_model":"one_api_gateway_api_per_polis","route_target":"authorized_api_gateway_to_csm_loopback_runtime_api","per_polis_api":true,"runtime_identity_verified":true},
    "api_gateway":{"api_count":1,"selected_api_id_hash":hash,"selected_api_name_hash":hash,"selected_stage_name_hash":hash,"selected_protocol_type":"HTTP","supported_route_keys":routes,"planned_route_keys":routes,"route_target_count":1,"integration_count":1,"integration_target_hashes":[hash]},
    "bridge":{"correlation_id":"csm-5039-abcdef0123456789","endpoint":"/api-gateway-bridge","http_status":200,"response_schema":"adl.csm.runtime_api.api_gateway_bridge.v1","runtime_owner":"csm","redacted_payload_ref":"redacted_api_gateway_bridge_payload.json"},
    "observability":{"cloudwatch_log_group_hash":hash,"eventbridge_bus_hash":hash,"cloudwatch_correlation_observed":true,"cloudwatch_event_count":1,"eventbridge_rule_count":1},
    "event_schema":{"schema":"adl.csm.api_gateway_bridge.event.v1","event_kinds":["success","denied","throttled","malformed_request","upstream_failure","degraded_csm_state"]},
    "negative_case_policy":{"missing_token":"api_gateway_authorization_denied"},
    "live_negative_cases":{"missing_token":"api_gateway_authorization_denied","missing_token_http_status":401,"malformed_request":"api_gateway_malformed_request","malformed_request_http_status":403,"malformed_request_error_class":"api_gateway_malformed_request","raw_error_recorded":false},
    "live_route_probes":{"default_route_is_not_substituted":true,"required_routes":routes,"missing":[],"probed":routes.iter().map(|r|json!({"route":r})).collect::<Vec<_>>()},
    "local_csm_api_policy":{"embedded_daemon_api":"loopback_only","runtime_api_path":"/api-gateway-bridge","direct_public_daemon_bind":false,"per_polis_api_gateway":true,"polis_id_hash":hash},
    "redaction":{"raw_account_id_recorded":false,"raw_api_id_recorded":false,"raw_invoke_url_recorded":false,"raw_authorization_material_recorded":false,"credentials_recorded":false}})
}
fn check(v: &Value, payload: &str) -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("summary.json");
    fs::write(&path, serde_json::to_vec(v)?)?;
    fs::write(
        temp.path().join("redacted_api_gateway_bridge_payload.json"),
        payload,
    )?;
    audit(&path)
}
#[test]
fn offline_positive_and_governance_mutations() {
    let v = valid();
    check(&v, "{}").unwrap();
    for (path, bad) in [
        ("/issue", json!(true)),
        ("/polis_ingress/per_polis_api", json!(false)),
        ("/api_gateway/api_count", json!(true)),
        ("/api_gateway/api_count", json!("1")),
        ("/api_gateway/supported_route_keys", json!(["$default"])),
        ("/bridge/http_status", json!(500)),
        ("/live_negative_cases/raw_error_recorded", json!(true)),
        ("/live_route_probes/probed", json!([])),
        (
            "/local_csm_api_policy/direct_public_daemon_bind",
            json!(true),
        ),
        ("/redaction/credentials_recorded", json!(true)),
    ] {
        let mut bad_value = v.clone();
        *bad_value.pointer_mut(path).unwrap() = bad;
        assert!(check(&bad_value, "{}").is_err(), "{path}");
    }
}
#[test]
fn raw_material_and_malformed_shapes_refuse() {
    let v = valid();
    for raw in [
        "123456789012",
        "execute-api.example",
        "Authorization:",
        "Bearer x",
        "AKIA",
        "ASIA",
        "aws_secret",
        "arn:aws:",
        &"a".repeat(64),
    ] {
        assert!(check(&v, raw).is_err(), "payload {raw}");
        let mut bad = v.clone();
        bad["extra"] = json!(raw);
        assert!(check(&bad, "{}").is_err(), "summary {raw}");
    }
    let mut bad = v.clone();
    bad["extra"] = json!("api-abcdefgh");
    assert!(check(&bad, "{}").is_err());
    for value in [json!([]), json!(null), json!({}), json!({"schema":true})] {
        assert!(check(&value, "{}").is_err());
    }
}
