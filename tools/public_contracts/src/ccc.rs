//! Deterministic fixture-derived CCC v0; never pricing or capability ranking.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};
pub const COUNTERS: &[&str] = &[
    "num_reframes",
    "num_low_adequacy_events",
    "num_iterations",
    "num_retries",
    "num_steps",
    "num_tool_calls",
    "num_model_calls",
    "num_validation_failures",
    "num_contradictions",
];
const DRIVERS: [&str; 4] = ["framing", "exploration", "execution", "residual_error"];
fn portable(text: &str) -> Result<()> {
    ensure!(
        !["/Users/", "/private/", "/tmp/"]
            .iter()
            .any(|p| text.contains(p))
            && !regex::Regex::new(r"[A-Za-z]:\\\\")?.is_match(text),
        "host-local absolute path"
    );
    Ok(())
}
fn number(twice: u64) -> Value {
    if twice.is_multiple_of(2) {
        json!(twice / 2)
    } else {
        json!(twice as f64 / 2.0)
    }
}
pub fn compute(v: &Value) -> Result<Value> {
    ensure!(
        v["schema_version"] == "adl.ccc.v0.fixture.v1",
        "unsupported fixture schema"
    );
    for key in ["run_id", "task_label", "trace_family", "source_note"] {
        ensure!(v[key].is_string(), "{key} must be a string");
    }
    let counters = v["counters"]
        .as_object()
        .context("counters must be an object")?;
    let mut c = BTreeMap::new();
    for key in COUNTERS {
        let n = counters
            .get(*key)
            .with_context(|| format!("missing required counter '{key}'"))?
            .as_u64()
            .filter(|n| *n <= 1_000_000_000_000)
            .with_context(|| {
                format!("{key} must be a nonnegative integer at most 1000000000000")
            })?;
        c.insert(*key, n);
    }
    let penalty = match v["termination_reason"].as_str() {
        Some("success") => 0,
        Some("bounded_failure" | "no_progress") => 5,
        _ => bail!("unsupported termination reason"),
    };
    portable(&serde_json::to_string(v)?)?;
    // Integer half-units preserve exact 0.5 step weights without float drift.
    let costs = [
        6 * c["num_reframes"] + 2 * c["num_low_adequacy_events"],
        2 * c["num_iterations"] + 4 * c["num_retries"],
        c["num_steps"] + 2 * c["num_tool_calls"] + 2 * c["num_model_calls"],
        4 * c["num_validation_failures"] + 4 * c["num_contradictions"] + 2 * penalty,
    ];
    let mut dominant = 0;
    for i in 1..4 {
        if costs[i] > costs[dominant] {
            dominant = i;
        }
    }
    let interpretation=match dominant {0=>"Framing cost dominates, so the run spent most effort finding a workable representation.",1=>"Exploration cost dominates, so search, retries, or branching drove the cost.",2=>"Execution cost dominates, so the selected frame required many steps or invocations.",_=>"Residual-error cost dominates, so validation churn or contradictions drove the cost."};
    let mut breakdown: serde_json::Map<String, Value> = COUNTERS
        .iter()
        .map(|key| ((*key).into(), json!(c[key])))
        .collect();
    breakdown.insert("termination_reason".into(), v["termination_reason"].clone());
    breakdown.insert("termination_penalty".into(), json!(penalty));
    Ok(
        json!({"run_id":v["run_id"],"task_label":v["task_label"],"trace_family":v["trace_family"],"source_note":v["source_note"],
    "ccc_metric":{"version":"v0","weights":{"framing":{"num_reframes":3,"num_low_adequacy_events":1},"exploration":{"num_iterations":1,"num_retries":2},"execution":{"num_steps":0.5,"num_tool_calls":1,"num_model_calls":1},"residual_error":{"num_validation_failures":2,"num_contradictions":2,"termination_penalty":1}},
    "component_costs":DRIVERS.iter().zip(costs).map(|(k,v)|((*k).into(),number(v))).collect::<serde_json::Map<String,Value>>(),"total":number(costs.iter().sum()),"dominant_cost_driver":DRIVERS[dominant],"interpretation":interpretation,"breakdown":breakdown},
    "claim_boundary":{"not_pricing":true,"not_moral_worth":true,"not_absolute_intelligence":true,"not_productivity_ranking":true,"not_cross_agent_normalized":true}}),
    )
}
pub fn report(directory: &Path) -> Result<Value> {
    let mut paths = fs::read_dir(directory)?
        .map(|p| p.map(|p| p.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.retain(|p| p.extension().is_some_and(|e| e == "json"));
    paths.sort();
    ensure!(!paths.is_empty(), "no fixture JSON files");
    let mut runs = Vec::new();
    for path in &paths {
        runs.push(compute(&serde_json::from_str::<Value>(
            &fs::read_to_string(path)?,
        )?)?);
    }
    runs.sort_by(|a, b| a["run_id"].as_str().cmp(&b["run_id"].as_str()));
    let mut ordered = runs.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| {
        a["ccc_metric"]["total"]
            .as_f64()
            .unwrap()
            .partial_cmp(&b["ccc_metric"]["total"].as_f64().unwrap())
            .unwrap()
            .then_with(|| a["run_id"].as_str().cmp(&b["run_id"].as_str()))
    });
    let low = ordered[0];
    let high = ordered[ordered.len() - 1];
    let mut drivers = BTreeMap::<String, u64>::new();
    for run in &runs {
        *drivers
            .entry(
                run["ccc_metric"]["dominant_cost_driver"]
                    .as_str()
                    .unwrap()
                    .into(),
            )
            .or_default() += 1;
    }
    let delta = high["ccc_metric"]["total"].as_f64().unwrap()
        - low["ccc_metric"]["total"].as_f64().unwrap();
    let note=format!("{} is {} CCC points higher than {}. The comparison is explained by {} dominance, not by an absolute capability claim.",high["run_id"].as_str().unwrap(),delta,low["run_id"].as_str().unwrap(),high["ccc_metric"]["dominant_cost_driver"].as_str().unwrap());
    let summarize_run = |run: &Value| json!({"run_id":run["run_id"],"total":run["ccc_metric"]["total"],"dominant_cost_driver":run["ccc_metric"]["dominant_cost_driver"]});
    let summary = json!({"run_count":runs.len(),"lowest_ccc_run":summarize_run(low),"highest_ccc_run":summarize_run(high),"dominant_driver_distribution":drivers,"comparison_note":note,
    "caveats":["CCC v0 is a deterministic fixture-derived effort signal.","CCC v0 is not pricing, moral worth, absolute intelligence, or productivity ranking.","CCC v0 is not cross-agent normalized and should not be used as a leaderboard.","Lower CCC can indicate easier task shape, better framing, or less validation churn; it is not a virtue score."]});
    Ok(
        json!({"schema_version":"adl.ccc.v0.report.v1","metric_version":"v0","source_fixtures":paths.iter().map(|p|format!("demos/fixtures/ccc_v0/{}",p.file_name().unwrap().to_string_lossy())).collect::<Vec<_>>(),
    "source_planning":[".adl/docs/TBD/CCC_METRIC_v0.md",".adl/docs/TBD/ccc/CCC_FIRST_PASS_PLAN.md",".adl/docs/TBD/MILESTONE_COMPRESSION_PLAN.md",".adl/docs/TBD/capability_testing/",".adl/docs/TBD/economics/REVIEW_SUMMARY_SHAPE_v0.md",".adl/docs/TBD/economics/EVALUATION_MODEL_v0.md","docs/planning/ADL_FEATURE_LIST.md"],"runs":runs,"summary":summary}),
    )
}
fn scalar(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string())
}
pub fn markdown(report: &Value) -> Result<String> {
    use std::fmt::Write;
    let mut rows = String::new();
    let mut interpretations = String::from("\n");
    for run in report["runs"].as_array().context("runs missing")? {
        let m = &run["ccc_metric"];
        let c = &m["component_costs"];
        writeln!(
            rows,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            scalar(&run["run_id"]),
            scalar(&run["task_label"]),
            scalar(&c["framing"]),
            scalar(&c["exploration"]),
            scalar(&c["execution"]),
            scalar(&c["residual_error"]),
            scalar(&m["total"]),
            scalar(&m["dominant_cost_driver"])
        )?;
        writeln!(
            interpretations,
            "- `{}`: {} Total CCC: `{}`.",
            scalar(&run["run_id"]),
            scalar(&m["interpretation"]),
            scalar(&m["total"])
        )?;
    }
    let s = &report["summary"];
    let low = &s["lowest_ccc_run"];
    let high = &s["highest_ccc_run"];
    let distribution = s["dominant_driver_distribution"]
        .as_object()
        .context("distribution missing")?
        .iter()
        .map(|(k, v)| format!("{}: {}", serde_json::to_string(k).unwrap(), v))
        .collect::<Vec<_>>()
        .join(", ");
    let comparison=format!("\n- Lowest CCC fixture: `{}` with total `{}`.\n- Highest CCC fixture: `{}` with total `{}`.\n- Dominant driver distribution: `{{{distribution}}}`.\n- Interpretation: {}\n",scalar(&low["run_id"]),scalar(&low["total"]),scalar(&high["run_id"]),scalar(&high["total"]),scalar(&s["comparison_note"]));
    let placeholders = regex::Regex::new(r"\{\{(RUN_ROWS|COMPARISON|INTERPRETATIONS)\}\}")?;
    Ok(placeholders
        .replace_all(
            include_str!("ccc_report.template.md"),
            |captures: &regex::Captures| match &captures[1] {
                "RUN_ROWS" => rows.clone(),
                "COMPARISON" => comparison.clone(),
                _ => interpretations.clone(),
            },
        )
        .into_owned())
}
pub fn cli(args: &[String]) -> Result<()> {
    let args: Vec<String> = args
        .iter()
        .flat_map(|arg| match arg.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![arg.clone()],
        })
        .collect();
    let mut fixtures = "demos/fixtures/ccc_v0".into();
    let mut output = "demos/v0.90.3/ccc_v0".into();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--help" || args[i] == "-h" {
            println!("usage: ccc-v0 [--fixtures-dir DIRECTORY] [--out-dir DIRECTORY]");
            return Ok(());
        }
        let value = args.get(i + 1).context("missing option value")?;
        match args[i].as_str() {
            "--fixtures-dir" => fixtures = std::path::PathBuf::from(value),
            "--out-dir" => output = std::path::PathBuf::from(value),
            _ => bail!("unknown option"),
        };
        i += 2;
    }
    let report = report(&fixtures)?;
    let json = serde_json::to_string_pretty(&report)? + "\n";
    let markdown = markdown(&report)?;
    portable(&json)?;
    portable(&markdown)?;
    fs::create_dir_all(&output)?;
    fs::write(output.join("ccc_v0_report.json"), json)?;
    fs::write(output.join("ccc_v0_report.md"), markdown)?;
    println!("wrote {}", output.join("ccc_v0_report.json").display());
    println!("wrote {}", output.join("ccc_v0_report.md").display());
    Ok(())
}
