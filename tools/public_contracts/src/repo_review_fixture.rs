//! Bounded fixture health only, not model-review quality or product proof.
use anyhow::Result;
use std::{fs, path::Path};
pub fn check(root: &Path) -> Result<bool> {
    let mut ok = true;
    for name in [
        "subject_manifest_template.json",
        "test_manifest_template.json",
        "run_manifest_template.json",
        "scorecard_template.json",
    ] {
        if !ok {
            break;
        }
        match fs::read(root.join(name))
            .map_err(anyhow::Error::from)
            .and_then(|raw| Ok(serde_json::from_slice::<serde_json::Value>(&raw)?))
        {
            Ok(_) => {}
            Err(e) => {
                println!("json_invalid: {name}: {e}");
                ok = false;
            }
        }
    }
    let fixture = root.join("fixture_definition.md");
    if !fixture.exists() {
        println!("missing_fixture_definition: {}", fixture.display());
        ok = false;
    } else {
        println!("fixture_definition: {}", fixture.display());
    }
    // Like the original, these are observations; their absence does not change
    // the JSON/definition health result into a claim about review acceptance.
    for name in [
        "target_repo_validator.rs",
        "target_repo_readme.md",
        "target_repo_deployment.md",
    ] {
        println!(
            "target_file: {name} exists={}",
            if root.join(name).exists() {
                "True"
            } else {
                "False"
            }
        );
    }
    println!("protocol_health: {}", if ok { "pass" } else { "fail" });
    Ok(ok)
}
