//! PVF local_contract: deterministic report refusal fixtures; tiny CPU, no OS effects.
//! Required admission gate, separate from actual sandbox and consumer execution.
use adl_public_contracts::install_validator::validate_interpreter_denials;
use serde_json::json;
#[test]
fn exact_denial_records_required() {
    let valid = json!({"interpreter_denial_probes":[{"case":"python3","status":"rejected","exit_code":71},{"case":"ruby","status":"rejected","exit_code":71}]});
    assert!(validate_interpreter_denials(&valid).is_ok());
    assert!(validate_interpreter_denials(&json!({})).is_err());
    for field in ["case", "status", "exit_code"] {
        let mut x = valid.clone();
        x["interpreter_denial_probes"][0]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert!(validate_interpreter_denials(&x).is_err());
    }
    let mut duplicate = valid.clone();
    duplicate["interpreter_denial_probes"][1] = duplicate["interpreter_denial_probes"][0].clone();
    assert!(validate_interpreter_denials(&duplicate).is_err());
    for code in [0, -1] {
        let mut x = valid.clone();
        x["interpreter_denial_probes"][0]["exit_code"] = json!(code);
        assert!(validate_interpreter_denials(&x).is_err());
    }
    let mut x = valid.clone();
    x["interpreter_denial_probes"].as_array_mut().unwrap().pop();
    assert!(validate_interpreter_denials(&x).is_err());
}
