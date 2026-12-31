//! Fixed offline Nessus regression data. No transport, process or owner effects.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

fn read(path: &Path) -> Result<Value> {
    let mut data = Vec::new();
    fs::File::open(path)?
        .take(1024 * 1024 + 1)
        .read_to_end(&mut data)?;
    ensure!(data.len() <= 1024 * 1024, "Nessus fixture input byte limit");
    Ok(serde_json::from_slice(&data)?)
}
fn write_new(path: &Path, value: &Value) -> Result<()> {
    let object = value
        .as_object()
        .context("fixture output must be an object")?;
    let mut fields = Vec::new();
    for (key, value) in object {
        let key_json = crate::nessus_portable_data::ascii_compact(&json!(key), false)?;
        let encoded = if key == "command_profile" {
            profile_bytes(value)?
        } else {
            crate::nessus_portable_data::ascii_compact(value, false)?
        };
        fields.push(format!("{key_json}:{encoded}"));
    }
    let data = format!("{{{}}}", fields.join(","));
    ensure!(
        data.len() <= 1024 * 1024,
        "Nessus fixture output byte limit"
    );
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(data.as_bytes())?;
    Ok(())
}
fn profile_bytes(profile: &Value) -> Result<String> {
    // Preserve the original Python insertion order, not serde map ordering.
    let object = profile
        .as_object()
        .context("fixture profile must be an object")?;
    ensure!(
        object.len() == 3
            && object.contains_key("argv")
            && object.contains_key("working_directory")
            && object.contains_key("environment_allowlist"),
        "fixture profile shape differs"
    );
    let compact = |v| crate::nessus_portable_data::ascii_compact(v, false);
    let bytes = format!(
        "{{\"argv\":{},\"working_directory\":{},\"environment_allowlist\":{}}}",
        compact(&profile["argv"])?,
        compact(&profile["working_directory"])?,
        compact(&profile["environment_allowlist"])?
    );
    Ok(bytes)
}
fn profile_digest(profile: &Value) -> Result<String> {
    Ok(format!(
        "{:x}",
        Sha256::digest(profile_bytes(profile)?.as_bytes())
    ))
}
pub fn request(revision: &str) -> Result<Value> {
    let profile = json!({"argv":["printf","portable-ok"],"working_directory":".","environment_allowlist":["PATH"]});
    Ok(
        json!({"schema":"adl.remote_validation.request.v1","request_id":"wp-5823-nessus-shell-adapter","checkout":".","revision":revision,"source_ref":"refs/heads/main","command_profile_digest":profile_digest(&profile)?,"command_profile":profile,"adapter":"nessus","requested_platform":"windows","resource_budget":{"cpu_cores":4,"memory_mib":4096,"timeout_seconds":60,"estimated_max_cost_microusd":null},"artifact_policy":{"paths":["summary.json"],"required":true,"max_total_bytes":1048576},"cancellation_file":null,"fallback":"offer_local"}),
    )
}
pub fn variant(case: &str, input: &Value) -> Result<Value> {
    let mut value = input.clone();
    ensure!(value.is_object(), "fixture request must be an object");
    let _ = profile_digest(&value["command_profile"])?;
    match case {
        "validation" => value["command_profile"]["argv"] = json!(["false"]),
        "timeout" | "cancel-after-start" => {
            value["command_profile"]["argv"] = json!(["sleep", "5"])
        }
        "cancel-before-start" => {}
        _ => anyhow::bail!("unknown Nessus fixture variant"),
    }
    if case == "timeout" {
        ensure!(
            value["resource_budget"].is_object(),
            "fixture budget must be an object"
        );
        value["resource_budget"]["timeout_seconds"] = json!(1);
    }
    if case == "cancel-after-start" {
        value["cancellation_file"] = json!("wp5823-nessus-cancel-after-start.signal");
    }
    if case == "cancel-before-start" {
        value["cancellation_file"] = json!("wp5823-nessus-cancel.signal");
    }
    value["command_profile_digest"] = json!(profile_digest(&value["command_profile"])?);
    Ok(value)
}
// Original whole-container assertions used Python equality. The fixed expected
// containers below contain only tiny numeric constants/booleans: preserve their
// JSON numeric equivalence without granting a generic expression evaluator.
fn container_equal(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && b.iter()
                    .all(|(k, v)| a.get(k).is_some_and(|a| container_equal(a, v)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| container_equal(a, b))
        }
        (Value::Number(a), Value::Bool(b)) => a.as_f64() == Some(if *b { 1.0 } else { 0.0 }),
        (Value::Bool(a), Value::Number(b)) => b.as_f64() == Some(if *a { 1.0 } else { 0.0 }),
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        _ => actual == expected,
    }
}
fn fields(value: &Value, expected: &[(&str, Value)]) -> Result<()> {
    for (pointer, expected) in expected {
        ensure!(
            value.pointer(pointer).is_some_and(|actual| {
                if expected.is_object() || expected.is_number() {
                    container_equal(actual, expected)
                } else {
                    actual == expected
                }
            }),
            "Nessus fixture mismatch at {pointer}"
        );
    }
    Ok(())
}
pub fn check(case: &str, value: &Value) -> Result<()> {
    match case {
        "passed" => {
            fields(
                value,
                &[
                    ("/schema_version", json!("adl.remote_validation_run.v1")),
                    ("/runner", json!("nessus")),
                    ("/status", json!("passed")),
                    ("/command", json!("printf remote-ok")),
                ],
            )?;
            ensure!(
                value
                    .get("resolved_commit")
                    .is_some_and(|v| v != &json!("unknown")),
                "Nessus fixture unresolved commit"
            );
            ensure!(
                value
                    .pointer("/logs/command")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.ends_with("command.log")),
                "Nessus fixture command log suffix differs"
            );
        }
        "builder" => fields(
            value,
            &[
                ("/status", json!("passed")),
                ("/builder_image", json!("example.invalid/adl-builder:test")),
                ("/builder_runtime", json!("auto")),
                ("/builder_pull_policy", json!("never")),
                ("/builder_image_local_present", json!(true)),
                ("/builder_image_pull_attempted", json!(false)),
                ("/resolved_builder_runtime", json!("docker")),
                ("/cache_status/cache_hits", json!("4")),
            ],
        )?,
        "builder-pull" => fields(
            value,
            &[
                ("/status", json!("passed")),
                ("/builder_pull_policy", json!("missing")),
                ("/builder_image_local_present", json!(true)),
                ("/builder_image_pull_attempted", json!(true)),
            ],
        )?,
        "failed" => {
            fields(
                value,
                &[
                    ("/status", json!("failed")),
                    ("/command", json!("printf should-not-run")),
                ],
            )?;
            let code = value
                .get("exit_code")
                .context("Nessus fixture exit code missing")?;
            ensure!(
                code != &json!(false) && !code.as_f64().is_some_and(|n| n == 0.0),
                "Nessus fixture exit code is zero"
            );
        }
        "transport" => fields(
            value,
            &[
                ("/status", json!("failed")),
                ("/transport_failure/summary_fetch_failed", json!(true)),
                ("/transport_failure/executor", json!("ssh")),
                ("/command", json!("printf no-transport")),
                ("/cleanup/attempted", json!(false)),
                ("/cleanup/complete", json!(false)),
                ("/failure_class", json!("provider_availability")),
            ],
        )?,
        "execution-provider" => fields(
            value,
            &[
                ("/outcome", json!("provider_unavailable")),
                (
                    "/cleanup",
                    json!({"attempted":false,"complete":false,"detail":"transport failed before remote process cleanup could be observed"}),
                ),
                ("/fallback/offered", json!(false)),
            ],
        )?,
        "execution-failed" | "execution-timeout" | "execution-cancel" => {
            let outcome = match case {
                "execution-failed" => "failed",
                "execution-timeout" => "timed_out",
                _ => "cancelled",
            };
            fields(
                value,
                &[
                    ("/outcome", json!(outcome)),
                    ("/cleanup/complete", json!(true)),
                    ("/fallback/offered", json!(false)),
                ],
            )?;
            if case == "execution-cancel" {
                fields(value, &[("/cleanup/attempted", json!(true))])?;
            }
        }
        _ => anyhow::bail!("unknown Nessus fixture check"),
    }
    Ok(())
}
pub fn check_portable(summary: &Value, result: &Value, revision: &str) -> Result<()> {
    fields(
        summary,
        &[
            ("/status", json!("passed")),
            ("/resolved_commit", json!(revision)),
            (
                "/command",
                json!("cd -- '.' && env -i PATH=\"${PATH-}\" 'printf' 'portable-ok'"),
            ),
        ],
    )?;
    fields(
        result,
        &[
            ("/revision", json!(revision)),
            (
                "/platform",
                json!({"os":"windows","architecture":"x86_64","native":false,"qualification":"fixture"}),
            ),
            ("/resource_budget/cpu_cores", json!(4)),
            ("/artifact_policy/paths", json!(["summary.json"])),
            ("/fallback/policy", json!("offer_local")),
        ],
    )?;
    let digests = result
        .get("artifact_digests")
        .and_then(Value::as_array)
        .context("Nessus fixture digests must be an array")?;
    ensure!(
        digests.first().and_then(|v| v.get("path")) == Some(&json!("summary.json")),
        "Nessus fixture first artifact differs"
    );
    Ok(())
}
pub fn cli(args: &[String]) -> Result<()> {
    match args {
        [action,path,revision] if action=="request" => write_new(Path::new(path),&request(revision)?)?,
        [action,case,input,output] if action=="variant" => write_new(Path::new(output),&variant(case,&read(Path::new(input))?)?)?,
        [action,case,path] if action=="check" => check(case,&read(Path::new(path))?)?,
        [action,summary,result,revision] if action=="check-portable" => check_portable(&read(Path::new(summary))?,&read(Path::new(result))?,revision)?,
        _=>anyhow::bail!("usage: nessus-fixture request NEW_OUTPUT REVISION | variant CASE INPUT NEW_OUTPUT | check CASE JSON | check-portable SUMMARY RESULT REVISION"),
    }
    Ok(())
}
