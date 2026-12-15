//! Workflow execution fields, rather than documentary YAML scalar matching.
use serde_yaml::Value;
fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    value.as_mapping()?.get(Value::String(name.into()))
}
fn default_shell(value: &Value) -> Option<&Value> {
    field(field(field(value, "defaults")?, "run")?, "shell")
}
fn steps(value: &Value, inherited: Option<&Value>, out: &mut Vec<String>) {
    let Some(sequence) = value.as_sequence() else {
        out.push("workflow steps could not be classified".into());
        return;
    };
    for step in sequence {
        if !step.is_mapping() || (field(step, "uses").is_some() == field(step, "run").is_some()) {
            out.push("workflow step execution could not be classified".into());
            continue;
        }
        if let Some(action) = field(step, "uses") {
            match action.as_str() {
                Some(name) if !name.contains("${{") => {
                    let name = name.to_ascii_lowercase();
                    if name.contains("setup-python")
                        || name.contains("setup-ruby")
                        || name.starts_with("docker://")
                    {
                        out.push("workflow interpreter/action image requires review".into());
                    }
                }
                _ => out.push("dynamic workflow action requires review".into()),
            }
        }
        if let Some(run) = field(step, "run") {
            let shell = field(step, "shell").or(inherited);
            match shell.and_then(Value::as_str) {
                Some(name) if ["bash", "sh", "zsh"].contains(&name) => {}
                None if shell.is_none() => {}
                _ => {
                    out.push("workflow shell requires review".into());
                    continue;
                }
            }
            if let Some(source) = run.as_str() {
                out.extend(crate::language_shell::inspect(source));
            } else {
                out.push("workflow run payload could not be classified".into());
            }
        }
    }
}
pub fn inspect(source: &str) -> Vec<String> {
    if source.len() > 1024 * 1024 {
        return vec!["workflow source bound exceeded".into()];
    }
    let value: Value = match serde_yaml::from_str(source) {
        Ok(value) => value,
        Err(_) => return vec!["workflow YAML could not be classified".into()],
    };
    let mut out = Vec::new();
    let Some(jobs) = field(&value, "jobs").and_then(Value::as_mapping) else {
        return vec!["workflow jobs could not be classified".into()];
    };
    for job in jobs.values() {
        if let Some(steps_value) = field(job, "steps") {
            // GitHub's implicit shell depends on the runner. Only the known
            // Unix defaults are classifiable here; explicit step shells override.
            let runner_known = field(job, "runs-on")
                .and_then(Value::as_str)
                .is_some_and(|r| r.starts_with("ubuntu-") || r.starts_with("macos-"));
            let unsupported = Value::String("__unclassified_runner_default__".into());
            let shell = default_shell(job)
                .or_else(|| default_shell(&value))
                .or_else(|| (!runner_known).then_some(&unsupported));
            steps(steps_value, shell, &mut out);
        } else if field(job, "uses").is_some() {
            out.push("reusable workflow requires execution inspection".into());
        } else {
            out.push("workflow job execution could not be classified".into());
        }
        if field(job, "container").is_some() || field(job, "services").is_some() {
            out.push("workflow container/service image requires review".into());
        }
    }
    out
}
