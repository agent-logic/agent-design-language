//! Serialize the existing local host-status fields; never contacts SSM or AWS.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;
const FIELDS: &[(&str, &str, bool)] = &[
    ("host_label", "HOST_LABEL", false),
    ("os_name", "OS_NAME", false),
    ("os_version", "OS_VERSION", false),
    ("repo_name", "REPO_NAME", false),
    ("repo_present", "REPO_PRESENT", true),
    ("git_branch", "GIT_BRANCH", false),
    ("git_commit_short", "GIT_COMMIT_SHORT", false),
    ("ssm_agent_installed", "SSM_AGENT_INSTALLED", true),
];
pub fn render(environment: &BTreeMap<String, String>, generated: &str) -> Result<String> {
    let mut pairs = vec![
        ("schema_version", json!("adl.local_polis_status.v1")),
        ("generated_at_utc", json!(generated)),
    ];
    for (key, env, bool_value) in FIELDS {
        let value = environment
            .get(*env)
            .with_context(|| format!("missing local status field {env}"))?;
        pairs.push((
            *key,
            if *bool_value {
                Value::Bool(value == "true")
            } else {
                json!(value)
            },
        ))
    }
    let lines = pairs
        .into_iter()
        .map(|(key, value)| {
            Ok(format!(
                "  {}: {}",
                super::first_proof::json_scalar(&json!(key))?,
                super::first_proof::json_scalar(&value)?
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(format!("{{\n{}\n}}\n", lines.join(",\n")))
}
pub fn cli(args: &[String]) -> Result<i32> {
    ensure!(
        args.is_empty(),
        "usage: polis-status-env (fields supplied by local host script)"
    );
    let mut env = BTreeMap::new();
    for (_, key, _) in FIELDS {
        env.insert(
            (*key).into(),
            std::env::var(key)
                .with_context(|| format!("missing or non-UTF8 local status field {key}"))?,
        );
    }
    let t = time::OffsetDateTime::now_utc();
    let stamp = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    );
    print!("{}", render(&env, &stamp)?);
    Ok(0)
}
