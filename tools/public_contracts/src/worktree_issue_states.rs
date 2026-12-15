//! Read-only issue-state adapter. Unknown/malformed input never supplies closure.
use anyhow::Result;
use regex::Regex;
use serde_json::Value;
pub fn parse(raw: &str) -> String {
    let pattern = Regex::new(r"(?s)(\[\s*\{.*\}\s*\])").unwrap();
    let Some(found) = pattern.find(raw) else {
        return String::new();
    };
    let Ok(Value::Array(issues)) = serde_json::from_str(&raw[found.range()]) else {
        return String::new();
    };
    let mut output = String::new();
    for issue in issues {
        let (Some(number), Some(state)) = (
            issue.get("number").and_then(Value::as_u64),
            issue.get("state").and_then(Value::as_str),
        ) else {
            continue;
        };
        let state = state.to_lowercase();
        if number > 0 && ["open", "closed"].contains(&state.as_str()) {
            output.push_str(&format!("{number}|{state}\n"));
        }
    }
    output
}
pub fn cli(args: &[String]) -> Result<()> {
    anyhow::ensure!(
        args.is_empty(),
        "usage: worktree-issue-states (input from ADL_WORKTREE_PRUNE_ISSUE_JSON)"
    );
    print!(
        "{}",
        parse(&std::env::var("ADL_WORKTREE_PRUNE_ISSUE_JSON").unwrap_or_default())
    );
    Ok(())
}
