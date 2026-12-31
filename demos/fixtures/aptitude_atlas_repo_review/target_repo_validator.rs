// Tiny bounded review fixture. Deliberately preserves the original unsafe
// shell-shaped string composition; no command is executed by this fixture.
use serde_json::{json, Value};
pub fn run_validation(user_input: &str) -> String {
    validate(format!("sh -c {user_input}"))
}
pub fn validate(command: String) -> String {
    command
}
pub fn build_manifest(payload: &Value) -> Result<Value, String> {
    let object = payload
        .as_object()
        .ok_or("manifest payload must be an object")?;
    let count = match object.get("items") {
        None => 0,
        Some(Value::Array(v)) => v.len(),
        Some(Value::Object(v)) => v.len(),
        Some(Value::String(v)) => v.chars().count(),
        _ => return Err("items has no length".into()),
    };
    Ok(json!({"name":object.get("name").unwrap_or(&Value::Null),"items":count}))
}
