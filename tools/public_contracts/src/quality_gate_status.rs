//! Propagate retained demo check failures; absence of FAIL is not qualification.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::fs;
pub fn failed(payload: &Value) -> Result<Vec<String>> {
    ensure!(
        payload.is_object(),
        "quality gate manifest must be an object"
    );
    let empty = serde_json::Map::new();
    let checks = match payload.get("checks") {
        None => &empty,
        Some(v) => v
            .as_object()
            .context("quality gate checks must be an object")?,
    };
    let mut failed = vec![];
    for (key, value) in checks {
        let row = value
            .as_object()
            .context("quality gate check must be an object")?;
        if row.get("status").is_some_and(|v| v == "FAIL") {
            failed.push(key.clone())
        }
    }
    failed.sort();
    Ok(failed)
}
pub fn cli(args: &[String]) -> Result<i32> {
    ensure!(
        args.len() == 2,
        "usage: quality-gate-status MANIFEST INSPECT_ONLY"
    );
    let payload: Value = serde_json::from_slice(&fs::read(&args[0])?)?;
    ensure!(
        payload.is_object(),
        "quality gate manifest must be an object"
    );
    let failed = failed(&payload)?;
    if !failed.is_empty() {
        eprintln!("quality gate failed checks: {}", failed.join(", "));
        eprintln!("quality gate manifest preserved at {}", args[0]);
        if args[1] != "1" {
            return Ok(1);
        }
    }
    Ok(0)
}
