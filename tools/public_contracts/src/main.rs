use anyhow::{bail, Result};
use std::path::PathBuf;
fn main() {
    if let Err(e) = run() {
        if e.downcast_ref::<adl_public_contracts::pr_stack::Usage>()
            .is_some()
        {
            eprintln!("{e}");
            std::process::exit(2);
        }
        if e.downcast_ref::<adl_public_contracts::records_hygiene::Usage>()
            .is_some()
        {
            eprintln!("{e}");
            std::process::exit(2);
        }
        if e.downcast_ref::<adl_public_contracts::repo_quality::Usage>()
            .is_some()
        {
            eprintln!("{e}");
            std::process::exit(2);
        }
        if std::env::args().nth(1).as_deref() == Some("compatibility") {
            eprintln!("adl_event component=compatibility_lockset outcome=refused reason={e}");
            std::process::exit(2);
        }
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}
fn run() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let action = a.first().map(String::as_str).unwrap_or("");
    if action == "nessus-bootstrap" {
        if let Err(error) = adl_public_contracts::nessus_bootstrap::cli(&a[1..]) {
            eprintln!("nessus-bootstrap: {error:#}");
            std::process::exit(2);
        }
        return Ok(());
    }
    if action == "signed-remote-steps" {
        if a.len() != 2 {
            bail!("usage: signed-remote-steps STEPS.json");
        }
        return adl_public_contracts::signed_remote_steps::verify(std::path::Path::new(&a[1]));
    }
    if action == "worktree-issue-states" {
        return adl_public_contracts::worktree_issue_states::cli(&a[1..]);
    }
    if action == "nessus-lane-data" {
        if let Err(error) = adl_public_contracts::nessus_lane_data::cli(&a[1..]) {
            eprintln!("run_validation_manager_nessus_lane: {error:#}");
            std::process::exit(2);
        }
        return Ok(());
    }
    if action == "validation-inventory" {
        if let Err(error) = adl_public_contracts::validation_inventory::cli(&a[1..]) {
            eprintln!("validation_inventory: {error:#}");
            std::process::exit(2);
        }
        return Ok(());
    }
    if action == "revision-inventory" {
        match adl_public_contracts::revision_inventory::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("revision_validation_inventory: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "runtime-qualification" {
        std::process::exit(adl_public_contracts::runtime_qualification::cli(&a[1..])?);
    }
    if action == "first-proof-generate" || action == "first-proof-validate" {
        return adl_public_contracts::first_proof::cli(&a[1..], action == "first-proof-validate");
    }
    if action == "demo-proof-coverage" {
        return adl_public_contracts::demo_coverage::cli(&a[1..]);
    }
    if action == "command-scan" {
        match adl_public_contracts::command_scan::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("command-scan: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "ccc-v0" {
        if let Err(error) = adl_public_contracts::ccc::cli(&a[1..]) {
            eprintln!("ERROR: {error:#}");
            std::process::exit(2);
        }
        return Ok(());
    }
    if action == "gcp-diagram" {
        return adl_public_contracts::gcp_diagram::cli(&a[1..]);
    }
    if action == "csm-gateway-proof" {
        if a.len() != 2 {
            bail!("usage: csm-gateway-proof SUMMARY.json");
        }
        adl_public_contracts::bridge_proof::audit(std::path::Path::new(&a[1]))?;
        println!("PASS validate_v0917_csm_api_gateway_bridge_proof");
        return Ok(());
    }
    if action == "durable-history-parent" {
        std::process::exit(adl_public_contracts::durable_history::cli(&a[1..]));
    }
    if matches!(
        action,
        "evidence-bundle" | "transition-dag" | "csdlc-demo-proof-contract"
    ) {
        std::process::exit(adl_public_contracts::retained_packets::cli(action, &a[1..]));
    }
    if matches!(
        action,
        "sprint-console" | "first-proof-readiness" | "obsmem-handoff"
    ) {
        std::process::exit(adl_public_contracts::packet_truth::cli(action, &a[1..]));
    }
    if action == "nessus-fixture" {
        return adl_public_contracts::nessus_fixture::cli(&a[1..]);
    }
    if action == "final-merge-gate-data" {
        match adl_public_contracts::merge_gate_data::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("final_merge_gate_data: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if action == "polis-status-env" {
        match adl_public_contracts::polis_status::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("polis_status: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "arxiv-workflow" {
        match adl_public_contracts::arxiv_workflow::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("arxiv_manuscript_workflow: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if action == "report-module-navigability" {
        match adl_public_contracts::module_navigability::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("report_module_navigability: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "report-large-rust-modules" {
        match adl_public_contracts::module_sizes::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("report_large_rust_modules: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "validation-manager" {
        match adl_public_contracts::validation_manager::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("validation_manager: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "validation-selector" {
        match adl_public_contracts::validation_selector::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("select_validation_lanes: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "repo-review-fixture" {
        if a.len() > 2 {
            bail!("usage: repo-review-fixture [FIXTURE_ROOT]");
        }
        let root = a.get(1).map(PathBuf::from).unwrap_or_else(|| {
            adl_public_contracts::root().join("demos/fixtures/aptitude_atlas_repo_review")
        });
        if !adl_public_contracts::repo_review_fixture::check(&root)? {
            std::process::exit(1);
        }
        return Ok(());
    }
    if action == "pr-stack" {
        if !adl_public_contracts::pr_stack::cli(&a[1..])? {
            std::process::exit(1);
        }
        return Ok(());
    }
    if action == "records-hygiene" {
        if !adl_public_contracts::records_hygiene::cli(&a[1..])? {
            std::process::exit(1);
        }
        return Ok(());
    }
    if action == "repo-quality-staleness" {
        if !adl_public_contracts::repo_quality::cli(&a[1..])? {
            std::process::exit(1);
        }
        return Ok(());
    }
    if action == "ghb-spec" {
        if a.len() != 1 {
            bail!("usage: ghb-spec");
        }
        adl_public_contracts::ghb_spec::check(&adl_public_contracts::root())?;
        println!(
            "PASS: GHB1414 proposed specification/profile/links; no runtime conformance claimed"
        );
        return Ok(());
    }
    if action == "merge-readiness" {
        if a.len() != 2 {
            bail!("usage: merge-readiness <packet-root>");
        }
        adl_public_contracts::merge_packet::check(
            std::path::Path::new(&a[1]),
            &adl_public_contracts::root(),
        )?;
        println!("merge_readiness_packet: PASS root={}", a[1]);
        return Ok(());
    }
    if action == "demo-static-server" {
        match adl_public_contracts::demo_server::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("demo_static_server: {error:#}");
                std::process::exit(2);
            }
        }
    }
    if action == "quality-gate-status" {
        match adl_public_contracts::quality_gate_status::cli(&a[1..]) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("quality_gate_status: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if action == "quality-review-surfaces" {
        if a.len() != 3 {
            bail!("usage: quality-review-surfaces <repo-root> <surface>");
        }
        adl_public_contracts::quality_surfaces::check(std::path::Path::new(&a[1]), &a[2])?;
        println!("v0913_quality_gate_review_surfaces: PASS surface={}", a[2]);
        return Ok(());
    }
    if action == "html-game-packet" {
        if a.len() != 2 {
            eprintln!("usage: html-game-packet <packet-root>");
            std::process::exit(2);
        }
        adl_public_contracts::packet_truth::html_game(std::path::Path::new(&a[1]))?;
        println!("five-minute-html-game-packet: PASS");
        return Ok(());
    }
    if action == "pvf-manifest" {
        if a.len() == 1 {
            eprintln!("usage: pvf-manifest <manifest.json> [manifest.json ...]");
            std::process::exit(2);
        }
        for path in &a[1..] {
            let data = serde_json::from_str(&std::fs::read_to_string(path)?)?;
            adl_public_contracts::pvf_manifest::validate(&data)?;
            println!("PASS: pvf manifest valid for {path}");
        }
        return Ok(());
    }
    if action == "release-version-source" {
        if a.len() != 3 {
            bail!("usage: release-version-source MANIFEST LOCK");
        }
        println!(
            "{}",
            adl_public_contracts::release_version::source(
                &std::fs::read_to_string(&a[1])?,
                &std::fs::read_to_string(&a[2])?
            )?
        );
        return Ok(());
    }
    if action == "release-version-metadata" {
        if a.len() != 3 {
            bail!("usage: release-version-metadata EXPECTED METADATA");
        }
        println!(
            "{}",
            adl_public_contracts::release_version::metadata(
                &a[1],
                &std::fs::read_to_string(&a[2])?
            )?
        );
        return Ok(());
    }
    if action == "pvf-data" {
        return adl_public_contracts::pvf_runner::cli(&a[1..]);
    }
    if action == "tool-registry" {
        if a.len() > 2 || (a.len() == 2 && a[1] != "--check") {
            bail!("usage: tool-registry [--check]");
        }
        return adl_public_contracts::tool_registry::execute(
            &adl_public_contracts::root(),
            a.len() == 2,
        );
    }
    if action == "prompt-schemas" {
        return adl_public_contracts::prompt_schemas::cli(&a[1..]);
    }
    if action == "architecture-docs" && a.len() <= 3 {
        let root = a
            .get(1)
            .map(PathBuf::from)
            .unwrap_or(std::env::current_dir()?);
        adl_public_contracts::document_packets::architecture(
            &root,
            a.get(2).map(std::path::Path::new),
        )?;
        println!("validate_architecture_docs: ok");
        return Ok(());
    }
    if action == "codebuddy-showcase" {
        if a.len() != 2 {
            eprintln!("usage: codebuddy-showcase <artifact-root>");
            std::process::exit(2);
        }
        adl_public_contracts::document_packets::showcase(std::path::Path::new(&a[1]))?;
        println!("validate_codebuddy_review_showcase_demo: ok");
        return Ok(());
    }
    if matches!(action, "planning-fill" | "planning-validate") {
        std::process::exit(adl_public_contracts::planning_template::cli(
            &a[1..],
            action == "planning-validate",
        ));
    }
    if action == "warm-cache" {
        std::process::exit(adl_public_contracts::warm_cache::cli(&a[1..]));
    }
    if action == "warm-cache-wrapper" && a.len() == 1 {
        let environment = std::env::vars().collect();
        let report =
            adl_public_contracts::warm_cache::wrapper(&adl_public_contracts::root(), &environment)?;
        if let Some(output) = environment
            .get("ADL_RUST_WARM_CACHE_OUTPUT")
            .filter(|s| !s.is_empty())
        {
            std::fs::write(output, format!("{report}\n"))?;
        }
        println!("{report}");
        std::process::exit(if report["errors"].as_u64().unwrap_or(0) == 0 {
            0
        } else {
            2
        });
    }
    if action == "adapter-evidence" && a.len() == 1 {
        let directory =
            adl_public_contracts::root().join("docs/repository-split/adapter-admission-1275");
        adl_public_contracts::adapter_evidence::verify(
            &adl_public_contracts::adapter_evidence::load(&directory)?,
        )?;
        println!("adapter evidence consistency: PASS (not lifecycle acceptance)");
        return Ok(());
    }
    if a.len() == 1 && matches!(action, "runtime-owner" | "codefriend-owner") {
        let probe = std::env::current_exe()?.with_file_name("adl-owner-probe");
        let result = if action == "runtime-owner" {
            adl_public_contracts::runtime_owner::run(&probe)?
        } else {
            adl_public_contracts::codefriend::run(&probe, false)?
        };
        println!("{result}");
        return Ok(());
    }
    if matches!(action, "metadata-check" | "metadata-binary") && a.len() == 3 && a[1] == "--input" {
        let metadata: serde_json::Value = serde_json::from_slice(&std::fs::read(&a[2])?)?;
        if action == "metadata-binary" {
            let target = metadata["target_directory"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("target_directory missing"))?;
            println!(
                "{}",
                std::path::Path::new(target).join("debug/adl").display()
            );
        } else {
            let packages = metadata["packages"]
                .as_array()
                .ok_or_else(|| anyhow::anyhow!("packages missing"))?;
            let local: std::collections::BTreeSet<_> = packages
                .iter()
                .filter(|p| p["source"].is_null())
                .filter_map(|p| p["name"].as_str())
                .collect();
            if local
                != std::collections::BTreeSet::from(["adl", "adl-schema", "adl-legacy-contracts"])
            {
                bail!("public CLI local dependency closure changed: {local:?}");
            }
            println!("public CLI private dependency count: 0");
        }
        return Ok(());
    }
    if action == "uts-install" && a.len() == 1 {
        println!("{}", adl_public_contracts::uts_install::run()?);
        return Ok(());
    }
    if action == "docs" && (a.len() == 1 || (a.len() == 2 && a[1] == "--self-test")) {
        if a.len() == 2 {
            adl_public_contracts::public_docs::self_test()?;
        }
        let errors = adl_public_contracts::public_docs::check(&adl_public_contracts::root())?;
        if !errors.is_empty() {
            bail!("{}", errors.join("\n"));
        }
        println!(
            "PASS public docs contract: links, anchors, command delegation and version sources"
        );
        return Ok(());
    }
    if action == "remote-consumer" && a.len() == 3 && a[1] == "--output" {
        let report = adl_public_contracts::distribution::consumer(std::path::Path::new(&a[2]))?;
        println!("{report}");
        return Ok(());
    }
    if action == "install-validator" && a.len() == 3 && a[1] == "--issue" {
        let result = adl_public_contracts::install_validator::run(a[2].parse()?)?;
        println!("{result}");
        std::process::exit(if result["status"] == "passed" { 0 } else { 2 });
    }
    if action == "network-probe" && a.len() == 1 {
        std::net::TcpStream::connect_timeout(
            &"127.0.0.1:9".parse()?,
            std::time::Duration::from_secs(2),
        )?;
        return Ok(());
    }
    if action == "install-proof" && a.len() == 3 && a[1] == "--output" {
        let report = adl_public_contracts::install::run(std::path::Path::new(&a[2]))?;
        println!("{report}");
        return Ok(());
    }
    if action == "compatibility" {
        let qualified = a.iter().any(|v| v == "--require-qualified");
        let values: Vec<_> = a[1..]
            .iter()
            .filter(|v| v.as_str() != "--require-qualified")
            .cloned()
            .collect();
        let options = options(&values)?;
        allowed(
            &options,
            &["--lockset", "--graph", "--rollback", "--evidence-root"],
        )?;
        let load = |k: &str| -> Result<serde_json::Value> {
            adl_public_contracts::compatibility::load(std::path::Path::new(
                options
                    .get(k)
                    .ok_or_else(|| anyhow::anyhow!("missing {k}"))?,
            ))
        };
        let report = adl_public_contracts::compatibility::verify(
            &load("--lockset")?,
            &load("--graph")?,
            &load("--rollback")?,
            options.get("--evidence-root").map(std::path::Path::new),
            qualified,
        )?;
        println!("{report}");
        return Ok(());
    }
    if action == "ghb-v1" {
        let command = a.get(1).map(String::as_str).unwrap_or("");
        let options = options(&a[2.min(a.len())..])?;
        let required = |k: &str| -> Result<&str> {
            options
                .get(k)
                .map(String::as_str)
                .ok_or_else(|| anyhow::anyhow!("missing {k}"))
        };
        let result = match command {
            "export" => {
                allowed(&options, &["--repository", "--output"])?;
                adl_public_contracts::ghb_distribution::export(
                    std::path::Path::new(required("--repository")?),
                    std::path::Path::new(required("--output")?),
                )?
            }
            "verify" => {
                allowed(&options, &["--artifact", "--manifest-sha256", "--extract"])?;
                adl_public_contracts::ghb_distribution::verify(
                    std::path::Path::new(required("--artifact")?),
                    required("--manifest-sha256")?,
                    options.get("--extract").map(std::path::Path::new),
                )?
            }
            "verify-root" => {
                allowed(&options, &["--root", "--manifest-sha256"])?;
                adl_public_contracts::ghb_distribution::verify_root(
                    std::path::Path::new(required("--root")?),
                    required("--manifest-sha256")?,
                )?
            }
            "validate" => {
                allowed(
                    &options,
                    &["--root", "--manifest-sha256", "--packet", "--context"],
                )?;
                let root = std::path::Path::new(required("--root")?);
                let schema = adl_public_contracts::ghb_distribution::verified_schema(
                    root,
                    required("--manifest-sha256")?,
                )?;
                let packet = adl_public_contracts::ghb_contract::parse(&std::fs::read(required(
                    "--packet",
                )?)?)?;
                let context = adl_public_contracts::ghb_contract::parse(&std::fs::read(
                    required("--context")?,
                )?)?;
                adl_public_contracts::ghb_contract::validate(&schema, &packet, &context)?
            }
            _ => bail!("unknown GHB distribution action"),
        };
        println!("{result}");
        return Ok(());
    }
    if matches!(action, "godel" | "remote-distribution") {
        let d = adl_public_contracts::distribution::Distribution::load(action == "godel")?;
        let command = a.get(1).map(String::as_str).unwrap_or("");
        let options = options(&a[2.min(a.len())..])?;
        let required = |k: &str| -> Result<&str> {
            options
                .get(k)
                .map(String::as_str)
                .ok_or_else(|| anyhow::anyhow!("missing {k}"))
        };
        let result = match command {
            "verify" => {
                allowed(&options, &["--artifact", "--extract"])?;
                d.verify(
                    std::path::Path::new(required("--artifact")?),
                    options.get("--extract").map(std::path::Path::new),
                )?
            }
            "verify-root" => {
                allowed(&options, &["--root"])?;
                d.verify_root(std::path::Path::new(required("--root")?))?
            }
            "export" => {
                allowed(&options, &["--repository", "--output"])?;
                d.export(
                    std::path::Path::new(required("--repository")?),
                    std::path::Path::new(required("--output")?),
                )?
            }
            _ => bail!("unknown distribution action"),
        };
        println!("{result}");
        return Ok(());
    }
    if matches!(action, "transpiler-pack" | "transpiler-install") {
        let options = options(&a[1..])?;
        let required = |k: &str| -> Result<&str> {
            options
                .get(k)
                .map(String::as_str)
                .ok_or_else(|| anyhow::anyhow!("missing {k}"))
        };
        let result = if action == "transpiler-pack" {
            allowed(&options, &["--binary", "--output"])?;
            adl_public_contracts::transpiler::build(
                &adl_public_contracts::root(),
                std::path::Path::new(required("--binary")?),
                std::path::Path::new(required("--output")?),
            )?
        } else {
            allowed(&options, &["--archive", "--sha256", "--destination"])?;
            adl_public_contracts::transpiler::install(
                std::path::Path::new(required("--archive")?),
                required("--sha256")?,
                std::path::Path::new(required("--destination")?),
            )?
        };
        println!("{result}");
        return Ok(());
    }
    if a.len() != 3 || a[1] != "--binary" {
        bail!("usage: adl-public-contracts CONTRACT --binary PATH; distribution and transpiler actions accept explicit named paths");
    }
    let binary = std::fs::canonicalize(PathBuf::from(&a[2]))?;
    let result = match action {
        "portable-workflow" => adl_public_contracts::portable::workflow(&binary)?,
        "resume-args" => adl_public_contracts::portable::resume(
            &binary,
            &std::env::current_exe()?.with_file_name("adl-argument-probe"),
        )?,
        "transpiler-test" => adl_public_contracts::transpiler::regressions(&binary)?,
        "session" => adl_public_contracts::session::run(&binary)?,
        "codefriend-dispatch" => adl_public_contracts::codefriend::run(&binary, true)?,
        "codefriend-owner" => adl_public_contracts::codefriend::run(&binary, false)?,
        "runtime-owner" => adl_public_contracts::runtime_owner::run(&binary)?,
        "runtime-dispatch" => adl_public_contracts::dispatch::runtime(&binary)?,
        "cli-refusals" => adl_public_contracts::dispatch::refusals(&binary)?,
        _ => bail!("unknown contract"),
    };
    println!("{result}");
    Ok(())
}
fn options(args: &[String]) -> Result<std::collections::BTreeMap<String, String>> {
    if !args.len().is_multiple_of(2) {
        bail!("option requires a value");
    }
    let mut result = std::collections::BTreeMap::new();
    for pair in args.chunks_exact(2) {
        if !pair[0].starts_with("--") || result.insert(pair[0].clone(), pair[1].clone()).is_some() {
            bail!("invalid or duplicate option");
        }
    }
    Ok(result)
}
fn allowed(options: &std::collections::BTreeMap<String, String>, names: &[&str]) -> Result<()> {
    if options.keys().any(|k| !names.contains(&k.as_str())) {
        bail!("unknown option");
    }
    Ok(())
}
