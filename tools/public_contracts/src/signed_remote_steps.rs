//! PVF local_contract: retained D11 outcome inspection only; no remote execution.
//! Deterministic JSON fixtures, small local CPU/disk; required port correspondence.
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::{fs, path::Path};

pub fn verify(path: &Path) -> Result<()> {
    let steps: Vec<Value> =
        serde_json::from_slice(&fs::read(path)?).context("D11 steps must be a JSON array")?;
    for row in &steps {
        let object = row.as_object().context("D11 step must be an object")?;
        if object
            .get("step_id")
            .is_some_and(|id| id.is_array() || id.is_object())
        {
            bail!("D11 step identity must be a scalar");
        }
    }
    for required in ["remote.mid", "local.last"] {
        // Match the original dictionary construction: the last matching row wins.
        let status = steps
            .iter()
            .rev()
            .find(|row| row.get("step_id").and_then(Value::as_str) == Some(required))
            .and_then(|row| row.get("status"));
        if status != Some(&Value::String("success".into())) {
            bail!(
                "D11 ERROR: expected {required} success in {}; got {status:?}",
                path.display()
            );
        }
    }
    Ok(())
}
