//! Local command metadata only; never launches a remote runner.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{fs, io::Read, path::Path};
pub fn portable_field(plan: &Value, field: &str) -> Result<String> {
    match field {
        "shell_command" | "source_ref" | "revision" | "fallback" => Ok(plan[field]
            .as_str()
            .context("portable plan field must be a string")?
            .into()),
        "cancellation_file" => match plan.get(field) {
            None | Some(Value::Null) => Ok(String::new()),
            Some(Value::String(value)) => Ok(value.clone()),
            _ => anyhow::bail!("portable cancellation file must be a string or null"),
        },
        "cpu_cores" | "memory_mib" | "timeout_seconds" => {
            let value = plan["resource_budget"][field]
                .as_u64()
                .filter(|v| *v > 0)
                .context("portable resource budget must be a positive integer")?;
            Ok(value.to_string())
        }
        _ => anyhow::bail!("unknown portable plan field"),
    }
}
pub fn selected(profile: &Value) -> Result<String> {
    let empty = Vec::new();
    let run = match profile.get("run") {
        None => &empty,
        Some(value) => value
            .as_array()
            .context("selected local lanes must be an array")?,
    };
    ensure!(
        run.len() == 1,
        "expected exactly one selected local lane, observed {}",
        run.len()
    );
    let command = run[0].get("command").and_then(Value::as_str).unwrap_or("");
    ensure!(!command.is_empty(), "selected local lane has no command");
    Ok(command.into())
}
pub fn rewrite(command: &str, changed: &Path) -> Result<String> {
    let changed = changed.canonicalize()?;
    let local = changed
        .to_str()
        .context("changed-files path is not UTF-8")?;
    let remote = ".adl/tmp/validation-manager-nessus-changed-files.txt";
    let quoted = crate::validation_manager::shell_quote(local);
    let rewritten = [local, quoted.as_str()]
        .into_iter()
        .find(|token| command.contains(token))
        .map(|token| command.replace(token, remote))
        .context("selected command did not include the changed-files path")?;
    let payload = crate::gcp_diagram::base64(&fs::read(&changed)?);
    Ok(format!(
        "mkdir -p .adl/tmp && printf %s {} | base64 -d > {remote} && {rewritten}",
        crate::validation_manager::shell_quote(&payload)
    ))
}
pub fn cli(args: &[String]) -> Result<()> {
    match args {
        [action, field] if action == "portable-field" => {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input)?;
            println!("{}", portable_field(&serde_json::from_str(&input)?, field)?);
        }
        [action, path] if action == "selected" => {
            println!("{}", selected(&serde_json::from_slice(&fs::read(path)?)?)?)
        }
        [action, command, path] if action == "rewrite" => {
            println!("{}", rewrite(command, Path::new(path))?)
        }
        _ => anyhow::bail!(
            "usage: nessus-lane-data selected PROFILE | rewrite COMMAND CHANGED_FILES | portable-field FIELD < PLAN_JSON"
        ),
    }
    Ok(())
}
