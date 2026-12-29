//! PVF local_contract: tiny deterministic refusal fixtures; no interpreter execution.
//! Required recurrence coverage; not a substitute for clean platform delivery.
use adl_ci_contracts::languages::violations;
#[test]
fn interpreter_entrypoints_and_launches_fail() {
    for (path, source) in [
        ("tool.rb", "puts 1"),
        ("tool.py", "print(1)"),
        ("renamed", "#!/usr/bin/env python3\nprint(1)"),
        ("hidden.md", "#!/usr/bin/ruby\nputs 1"),
        ("build.sh", "python3 -c 'print(1)'"),
        ("build.sh", "env ruby -e 'puts 1'"),
        (
            "build.rs",
            "fn main() { let p = Command::new(\"python3\"); }",
        ),
        ("tool.mjs", "spawnSync('/usr/bin/ruby', ['-e','puts 1']);"),
        (".github/workflows/ci.yaml", "run: python3 -c 'print(1)'"),
        ("build.sh", "echo x; command python3 tool"),
    ] {
        assert!(
            !violations(path, false, source.as_bytes()).is_empty(),
            "{path}: {source}"
        );
    }
}
#[test]
fn documentary_references_are_inert() {
    for (path, source) in [
        (
            "docs/history.md",
            "Previously ran python3 tool.py; do not replay.",
        ),
        ("records.json", "{\"historical_command\":\"ruby old.rb\"}"),
        (
            "source.rs",
            "fn main() { let extension = if path.ends_with(\".py\") { \"Python\" } else { \"Ruby\" }; }",
        ),
        ("docs/history.yaml", "historical_command: python3 old.py"),
        ("build.sh", "# python3 was retired\ncargo test"),
        (
            "source.rs",
            "// Command::new(\"ruby\") was removed\nfn main() {}",
        ),
    ] {
        assert!(
            violations(path, false, source.as_bytes()).is_empty(),
            "{path}"
        );
    }
}

#[test]
fn rust_launch_ast_distinguishes_inert_examples() {
    for source in [
        r#"fn main() { Command::new(
 "python3"
); }"#,
        r#"fn main() { Command::new("env").args(["python3", "tool"]); }"#,
    ] {
        assert!(!violations("build.rs", false, source.as_bytes()).is_empty());
    }
    for source in [
        r##"fn main() { let historical = r#"Command::new("ruby")"#; }"##,
        r#"/* Command::new("ruby") */ fn main() {}"#,
    ] {
        assert!(violations("build.rs", false, source.as_bytes()).is_empty());
    }
}

#[test]
fn rust_command_aliases_and_constructor_reference_escapes_cannot_hide_launches() {
    for source in [
        r#"use std::process::Command as Exec; fn main() { Exec::new("ruby"); }"#,
        r#"use std::{process::{Command as Exec}}; fn main() { Exec::new("env").args(["python3", "x"]); }"#,
        r#"type Exec = std::process::Command; fn main() { Exec::new("ruby"); }"#,
        r#"type Later = Exec; use std::process::Command as Exec; fn main() { Later::new("sh").args(["-c", "python3 x"]); }"#,
        r#"fn main() { let make = Command::new; make("ruby"); }"#,
        r#"use std::process::Command as Exec; fn main() { let make = Exec::new; make("ruby"); }"#,
        r#"fn main() { callback(std::process::Command::new); }"#,
        r#"fn main() { (Command::new)("ruby"); }"#,
        r#"fn main() { <std::process::Command>::new("ruby"); }"#,
        r#"type Exec = (std::process::Command); fn main() { <Exec>::new("ruby"); }"#,
        r#"type Exec = std::process::Command; fn main() { callback(<Exec>::new); }"#,
        r#"fn main() { let mut cmd = Command::new("env"); cmd.arg("ruby").status(); }"#,
        r#"fn main() { let mut cmd; cmd = Command::new("env"); cmd.arg("ruby").status(); }"#,
        r#"fn main() { let value = Holder { cmd: Command::new("env") }; value.cmd.arg("ruby").status(); }"#,
    ] {
        assert!(
            !violations("fixture.rs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for source in [
        r#"use std::process::Command as Exec; fn main() { Exec::new("echo").args(["ruby", "python3"]); }"#,
        r#"type Later = Exec; type Exec = std::process::Command; fn main() { Later::new("echo"); }"#,
        r#"use std::fs::File as Exec; fn main() { Exec::open("python3"); let make = File::open; }"#,
        r#"type Exec = std::fs::File; fn main() { Exec::open("ruby"); }"#,
        r#"type Exec = (std::process::Command); fn main() { <Exec>::new("echo").arg("ruby"); }"#,
        r#"fn main() { let status = Command::new("echo").arg("ruby").status(); }"#,
        r#"fn main() { let status = Command::new("echo").status().unwrap(); }"#,
        r#"fn main() { let output = Command::new("echo").output()?; }"#,
        r##"fn main() { let history = r#"use std::process::Command as Exec; Exec::new("ruby")"#; }"##,
        r#"// type Exec = Command; Exec::new("ruby")
        fn main() {}"#,
    ] {
        let found = violations("fixture.rs", false, source.as_bytes());
        assert!(found.is_empty(), "{source}: {found:?}");
    }
}

#[test]
fn rust_builder_aggregate_and_return_escapes_require_classification() {
    for source in [
        r#"fn main(){let mut cmd = (Command::new("env"),).0; cmd.arg("ruby");}"#,
        r#"fn main(){let cmd = &mut [Command::new("env")][0]; cmd.arg("ruby");}"#,
        r#"fn main(){let cmd = values[consume(Command::new("env"))];}"#,
        r#"fn main(){let cmd = Some(Command::new("env")).unwrap(); cmd.arg("ruby");}"#,
        r#"fn main(){let (cmd,) = (Command::new("env"),); cmd.arg("ruby");}"#,
        r#"fn main(){let cmds = [Command::new("env")]; cmds[0].arg("ruby");}"#,
        r#"fn main(){let cmd = &mut Command::new("env"); cmd.arg("ruby");}"#,
        r#"fn make()->Command{Command::new("env")}"#,
        r#"fn make()->Command{return Command::new("env");}"#,
        r#"fn main(){let make = || Command::new("env");}"#,
        r#"fn main(){let cmd = match flag { true => Command::new("env"), _ => Command::new("echo") };}"#,
        r#"fn main(){consume(Command::new("env"));}"#,
        r#"fn main(){receiver.consume(Some(Command::new("env")));}"#,
    ] {
        assert!(
            !violations("fixture.rs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for source in [
        r#"fn main(){let status = (Command::new("echo").status().unwrap(),).0;}"#,
        r#"fn main(){let status = [Command::new("echo").status().unwrap()][0];}"#,
        r#"fn main(){let result = Some(Command::new("echo").status()).unwrap();}"#,
        r#"fn main(){let results = [Command::new("echo").status().unwrap()];}"#,
        r#"fn main(){consume(Command::new("echo").output()?);}"#,
        r#"fn main(){let make = || Command::new("echo").output();}"#,
        r#"fn make()->Output{Command::new("echo").output().unwrap()}"#,
        r#"fn main(){let history = "let cmd = Some(Command::new(\"ruby\"))";}"#,
    ] {
        let found = violations("fixture.rs", false, source.as_bytes());
        assert!(found.is_empty(), "{source}: {found:?}");
    }
}

#[test]
fn rust_macro_process_tokens_require_review_but_literal_history_is_inert() {
    for source in [
        r#"macro_rules! run {()=>{Command::new("ruby").status()}} fn main(){run!();}"#,
        r#"use std::process::Command as Exec; fn main(){unknown!((Exec::new("ruby")));}"#,
        r#"type r#Exec = std::process::Command; fn main(){unknown!({r#Exec::new("ruby")});}"#,
        r#"fn main(){unknown!(use std::process::Command as Exec; Exec::new("ruby"));}"#,
        r#"fn main(){unknown!(Command::new);}"#,
        r#"fn main(){stringify!(Command::new("ruby"));}"#,
        r#"macro_rules! stringify {($x:expr)=>{$x}} fn main(){stringify!(Command::new("ruby"));}"#,
        r#"fn main(){unknown!(Command::new("echo"));}"#,
        r#"fn main(){r#Command::r#new("env").r#arg("ruby").status();}"#,
    ] {
        assert!(
            !violations("fixture.rs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for source in [
        r#"fn main(){println!("Command::new(\"ruby\")");}"#,
        r##"fn main(){unknown!(r#"Command::new("ruby")"#);}"##,
        r#"fn main(){assert_eq!("Command", "Command"); /* Command::new("ruby") */}"#,
        r#"fn main(){unknown!(File::open("ruby"));}"#,
        r#"use std::fs::File as Exec; fn main(){unknown!(Exec::open("ruby"));}"#,
        r#"fn main(){r#Command::r#new("echo").r#arg("ruby").status();}"#,
    ] {
        let found = violations("fixture.rs", false, source.as_bytes());
        assert!(found.is_empty(), "{source}: {found:?}");
    }
}

#[test]
fn unpacked_package_members_and_opaque_payloads() {
    use adl_ci_contracts::languages::check_package;
    use std::fs;
    let dir = tempfile::tempdir().unwrap();
    assert!(check_package(dir.path()).is_err());
    fs::write(
        dir.path().join("README.md"),
        "Historical python3 tool.py command.",
    )
    .unwrap();
    assert!(check_package(dir.path()).is_ok());
    for (name, body) in [
        ("run.py", "print(1)"),
        ("renamed", "#!/usr/bin/ruby\nputs 1"),
        ("nested.tar.gz", "opaque"),
    ] {
        fs::write(dir.path().join(name), body).unwrap();
        assert!(check_package(dir.path()).is_err(), "{name}");
        fs::remove_file(dir.path().join(name)).unwrap();
    }
}
#[cfg(unix)]
#[test]
fn package_link_boundaries() {
    use adl_ci_contracts::languages::check_package;
    use std::{fs, os::unix::fs::symlink};
    let dir = tempfile::tempdir().unwrap();
    symlink("/usr/bin/python3", dir.path().join("run")).unwrap();
    assert!(check_package(dir.path()).is_err());
    fs::remove_file(dir.path().join("run")).unwrap();
    fs::write(dir.path().join("payload.py"), "print(1)").unwrap();
    symlink("payload.py", dir.path().join("run")).unwrap();
    assert!(check_package(dir.path()).is_err());
}

#[test]
fn js_calls_across_whitespace_and_inert_strings() {
    for source in [
        "spawnSync(\n\"ruby\", []);",
        "spawnSync(\"env\", [\"python3\", \"tool\"]);",
        "exec(\"python3 tool\");",
    ] {
        assert!(!violations("tool.mjs", false, source.as_bytes()).is_empty());
    }
    for source in [
        "const old = 'spawnSync(\"ruby\")';",
        "/* spawnSync(\"ruby\") */",
        "spawnSync(\"sh\", [\"-c\", \"echo python3\"]);",
    ] {
        assert!(violations("tool.mjs", false, source.as_bytes()).is_empty());
    }
    assert!(violations(
        "tool.rs",
        false,
        br#"fn main() { Command::new("sh").args(["-c", "echo python3"]); }"#
    )
    .is_empty());
}

#[test]
fn partial_literals_and_dynamic_rust_targets_refuse() {
    assert!(!violations("tool.mjs", false, br#"spawnSync("py" + "thon3", []);"#).is_empty());
    for source in [
        r#"fn main() { Command::new(program); }"#,
        r#"fn main() { Command::new(concat!("py", "thon3")); }"#,
    ] {
        assert!(!violations("tool.rs", false, source.as_bytes()).is_empty());
    }
}

#[test]
fn javascript_syntax_preserves_templates_regex_and_import_aliases() {
    for source in [
        r#"console.log(`result: ${value}`);"#,
        r#"const example = /spawnSync("ruby")/;"#,
    ] {
        assert!(violations("tool.mjs", false, source.as_bytes()).is_empty());
    }
    assert!(!violations(
        "tool.mjs",
        false,
        br#"import {spawnSync as run} from 'node:child_process'; run('ruby', []);"#
    )
    .is_empty());
}

#[test]
fn computed_commonjs_and_regex_method_boundaries() {
    for source in [
        r#"cp["spawnSync"]("ruby", []);"#,
        r#"const {spawnSync: run} = require("node:child_process"); run("ruby");"#,
    ] {
        assert!(!violations("x.mjs", false, source.as_bytes()).is_empty());
    }
    for source in [r#"/pattern/.exec(value);"#, r#"regex.exec(input);"#] {
        assert!(violations("x.mjs", false, source.as_bytes()).is_empty());
    }
}

#[test]
fn imports_bind_only_child_process_sources() {
    assert!(!violations(
        "x.mjs",
        false,
        br#"import cp from "node:child_process"; cp.exec("ruby -e 'puts 1'");"#
    )
    .is_empty());
    assert!(violations(
        "x.mjs",
        false,
        br#"import * as regex from "./regex.mjs"; regex.exec(input);"#
    )
    .is_empty());
    assert!(violations(
        "x.mjs",
        false,
        br#"import {exec as match} from "./regex.mjs"; match(input);"#
    )
    .is_empty());
}
#[test]
fn shell_ast_distinguishes_inert_arguments_and_literal_heredocs() {
    for source in [
  "printf '%s' 'python3 -c print(1)'",
  "bash workflow_guardrails.sh safe-report-command --command \"python3 - <<'PY'\\nprint(1)\\nPY\"",
  "env printf '%s' python3",
  "command -v python3",
  "bash -c 'echo python3'",
  "cat <<'EOF'\npython3 -c 'print(1)'\n$(ruby -e 'puts 1')\nEOF\n",
  "# Previously ran ruby old.rb\ncargo test",
 ] {let v=violations("fixture.sh",false,source.as_bytes());assert!(v.is_empty(),"{source}: {v:?}")}
}
#[test]
fn shell_ast_refuses_disguised_wrapped_and_embedded_execution() {
    for source in [
        "py\\thon3 -c 'print(1)'",
        "'py'\"thon3\" -c 'print(1)'",
        "$'python\\x33' -c 'print(1)'",
        "p=py; \"${p}thon3\" -c 'print(1)'",
        "env -S 'python3 -c print(1)'",
        "env --split-string='-i python3 -c print(1)'",
        "env -- X=1 python3 -c 'print(1)'",
        "sudo -u fixture python3 -c 'print(1)'",
        "timeout -- 1s python3 -c 'print(1)'",
        "exec -a fixture python3 -c 'print(1)'",
        "xargs -I '{}' '{}' -c payload",
        "eval 'python3 -c print(1)'",
        "eval \"$(printf '%s' hidden | base64 -d)\"",
        "bash -lc 'python3 -c print(1)'",
        "bash -c \"$PAYLOAD\"",
        "printf '%s' hidden | base64 -d | bash",
        "bash <<'EOF'\npython3 -c 'print(1)'\nEOF\n",
        "cat <<EOF\n$(python3 -c 'print(1)')\nEOF\n",
        "echo \"$(python3 -c 'print(1)')\"",
        "ruby3.3 -e 'puts 1'",
        "python3.14t -c 'print(1)'",
    ] {
        let v = violations("fixture.sh", false, source.as_bytes());
        assert!(!v.is_empty(), "{source}")
    }
}
#[test]
fn shell_stdin_find_and_generated_payload_boundaries_refuse() {
    for source in [
        "printf payload | sh -",
        "printf payload | sh -s -- argument",
        "sh - <<'EOF'\npython3 -c 'print(1)'\nEOF\n",
        "sh -s -- argument <<'EOF'\npython3 -c 'print(1)'\nEOF\n",
        "find . -exec python3 -c 'print(1)' \\;",
        "find . -execdir ruby -e 'puts 1' \\;",
        "find . -ok python3 -c 'print(1)' \\;",
        "find . -okdir env ruby -e 'puts 1' \\;",
        "find . -exec '{}' \\;",
        "find . \"$action\" python3 \\;",
        "builtin eval 'python3 -c print(1)'",
        "nohup python3 -c 'print(1)'",
        "alias p='python3 -c print(1)'; p",
        "hash -p /usr/bin/python3 p; p",
        "cat > disguised <<'EOF'\n#!/usr/bin/ruby\nputs 1\nEOF\n",
        "printf opaque | base64 -d > disguised; ./disguised",
    ] {
        let v = violations("fixture.sh", false, source.as_bytes());
        assert!(!v.is_empty(), "{source}")
    }
    for source in [
        "find . -exec printf '%s' python3 \\;",
        "alias p='echo python3'",
        "cat <<'EOF'\n# Historical example\n#!/usr/bin/ruby\nputs 1\nEOF\n",
    ] {
        let v = violations("fixture.sh", false, source.as_bytes());
        assert!(v.is_empty(), "{source}: {v:?}")
    }
}
#[test]
fn node_inline_and_stdin_javascript_execution_boundaries() {
    for source in [
  r#"node -e "require('child_process').spawnSync('python3',['-c','print(1)'])""#,
  r#"node --eval="require('child_process').execFileSync('/tmp/path space/python3',['-c','print(1)'])""#,
  "node -e \"$PAYLOAD\"",
  "printf opaque | node -",
  "node - <<'JS'\nrequire('child_process').spawnSync('ruby',['-e','puts 1']);\nJS\n",
  "node --input-type=module <<'JS'\nimport {spawnSync} from 'node:child_process'; spawnSync('python3',[]);\nJS\n",
 ] {assert!(!violations("fixture.sh",false,source.as_bytes()).is_empty(),"{source}")}
    for source in [
        "node -e \"console.log('python3 is a historical example')\"",
        "node - <<'JS'\nconsole.log('ruby is historical text');\nJS\n",
        "node --version",
    ] {
        let v = violations("fixture.sh", false, source.as_bytes());
        assert!(v.is_empty(), "{source}: {v:?}")
    }
}
#[test]
fn javascript_eval_function_and_aliases_inspect_code_but_not_ordinary_strings() {
    for source in [
        r#"eval("require('child_process').spawnSync('python3',[])");"#,
        r#"globalThis['eval']("require('child_process').spawnSync('ruby',[])");"#,
        r#"(0, eval)("require('child_process').spawnSync('ruby',[])");"#,
        r#"new Function("require('child_process').spawnSync('python3',[])")();"#,
        r#"const evaluate=eval; evaluate("require('child_process').spawnSync('python3',[])");"#,
        r#"let e;if (flag) e=eval;else e=Function; e("require('child_process').spawnSync('python3',[])","return 1");"#,
        "eval(payload);",
        "new Function(payload);",
    ] {
        assert!(
            !violations("fixture.js", false, source.as_bytes()).is_empty(),
            "{source}"
        )
    }
    for source in [
        r#"const historical="eval('ruby old.rb')";"#,
        r#"eval("console.log('python3 was retired')");"#,
        r#"const history={eval(value){return value}}; history.eval("python3 is historical");"#,
        "eval(); Function(); eval(123);",
    ] {
        let v = violations("fixture.js", false, source.as_bytes());
        assert!(v.is_empty(), "{source}: {v:?}")
    }
}
#[test]
fn interpreter_versions_wrappers_and_space_containing_paths_refuse() {
    for (path, source) in [
        ("hidden.md", "#!/usr/bin/env -S 'ruby3.3 -w'\nputs 1\n"),
        ("hidden.md", "#!/usr/bin/python3.14t\nprint(1)\n"),
        (
            "fixture.rs",
            r#"fn main(){Command::new("/tmp/path space/python3");}"#,
        ),
        ("fixture.js", r#"spawnSync('/tmp/path space/python3',[]);"#),
        ("fixture.sh", "pip3 install package"),
        ("fixture.sh", "gem build package.gemspec"),
    ] {
        assert!(
            !violations(path, false, source.as_bytes()).is_empty(),
            "{path}: {source}"
        )
    }
}
#[test]
fn attached_node_options_and_evaluator_method_dispatch_refuse() {
    for source in [
        r#"node -e"require('child_process').spawnSync('python3',[])""#,
        r#"node -p"require('child_process').spawnSync('ruby',[])""#,
        r#"node -pe"require('child_process').spawnSync('ruby',[])""#,
        r#"node -pe "require('child_process').spawnSync('ruby',[])""#,
        r#"node -ep "require('child_process').spawnSync('python3',[])""#,
        r#"node -e 'console.log(1)' -e "require('child_process').spawnSync('ruby',[])""#,
        "node --import=data:text/javascript,opaque -e 'console.log(1)'",
        "printf opaque | node -i -e 'console.log(1)'",
    ] {
        assert!(
            !violations("fixture.sh", false, source.as_bytes()).is_empty(),
            "{source}"
        )
    }
    for source in [
        r#"eval.call(null,"require('child_process').spawnSync('python3',[])");"#,
        r#"eval.apply(null,["require('child_process').spawnSync('ruby',[])"]);"#,
        r#"Function.call(null,"require('child_process').spawnSync('python3',[])")();"#,
        r#"const e=eval; const bound=e.bind(null,payload);bound();"#,
        r#"const call=eval.call;call.call(eval,null,payload);"#,
        r#"eval.call.call(eval,null,payload);"#,
    ] {
        assert!(
            !violations("fixture.js", false, source.as_bytes()).is_empty(),
            "{source}"
        )
    }
    for source in [
        r#"node -e"console.log('python3 is history')""#,
        r#"node -e 'console.log(1)' -- -e 'ruby is ordinary argv text'"#,
    ] {
        let v = violations("fixture.sh", false, source.as_bytes());
        assert!(v.is_empty(), "{source}: {v:?}")
    }
}

#[test]
fn rust_process_argv_preserves_execution_positions_and_nested_calls() {
    for source in [
        r#"fn main() { Command::new("sh").args(["-c", "echo", "python3"]).status(); }"#,
        r#"fn main() { Command::new("env").arg("echo").arg("python3").status(); }"#,
        r#"fn main() { Command::new("node").args(["-e", "console.log('python3')"]); }"#,
    ] {
        assert!(
            violations("tool.rs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for source in [
        r#"fn main() { Command::new("sh").arg("-c").arg(payload).status(); }"#,
        r#"fn main() { Command::new("env").args(&["sh", "-c", "python3 x"]); }"#,
        r#"fn main() { Command::new("node").args(["-e", "require('child_process').execSync('ruby x')"]); }"#,
        r#"fn main() { Command::new("echo").arg(Command::new("ruby").output()); }"#,
    ] {
        assert!(
            !violations("tool.rs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
}

#[test]
fn process_argv_grouping_reset_and_javascript_api_kinds() {
    for source in [
        r#"fn main() { (Command::new("env")).arg("ruby").status(); }"#,
        r#"fn main() { Command::new("env").arg("echo").args_clear().arg("python3").status(); }"#,
    ] {
        assert!(
            !violations("tool.rs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for source in [
        r#"spawnSync('sh', ['-c', 'echo', 'python3']);"#,
        r#"spawnSync('env', ['echo', 'python3']);"#,
        r#"execFileSync('/a path/native tool', ['python3']);"#,
        r#"import {execSync as run} from 'node:child_process'; run('echo python3');"#,
    ] {
        assert!(
            violations("tool.mjs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for source in [
        r#"spawnSync('node', ['-e', "require('child_process').execSync('ruby x')"]);"#,
        r#"spawnSync('sh', ['-c', payload]);"#,
        r#"import {execSync as run} from 'node:child_process'; run('echo ok; python3 x');"#,
        r#"const {execSync: run} = require('child_process'); run('ruby x');"#,
    ] {
        assert!(
            !violations("tool.mjs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
}

#[test]
fn process_shell_options_and_unclassified_stdin_refuse() {
    for source in [
        "spawnSync('python3 -V', {shell: true});",
        "execFileSync('echo; ruby x', [], {shell: '/bin/sh'});",
        "spawnSync('native', [], options);",
        "spawnSync('native', {...options});",
        "spawnSync('native', {[name]: false});",
        "spawnSync('sh', []);",
    ] {
        assert!(
            !violations("tool.mjs", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    assert!(violations(
        "tool.mjs",
        false,
        b"spawnSync('echo', ['python3'], {shell:false, encoding:'utf8'});"
    )
    .is_empty());
    assert!(!violations(
        "tool.rs",
        false,
        br#"fn main() { Command::new("sh").spawn(); }"#
    )
    .is_empty());
}

#[test]
fn workflow_execution_fields_distinguish_documentary_yaml() {
    let prefix = "name: Historical python3 usage\nenv:\n  OLD_COMMAND: python3 old.py\njobs:\n  proof:\n    runs-on: ubuntu-latest\n    steps:\n";
    for step in [
        "      - name: ruby example\n        run: echo python3\n",
        "      - uses: actions/checkout@pinned\n        with:\n          historical: python3\n",
        "      - run: |\n          cat <<'DATA'\n          python3 old.py\n          DATA\n",
    ] {
        let source = format!("{prefix}{step}");
        assert!(
            violations(".github/workflows/ci.yml", false, source.as_bytes()).is_empty(),
            "{source}"
        );
    }
    for step in [
        "      - run: |\n          echo ok\n          python3 tool.py\n",
        "      - run: ruby tool.rb\n",
        "      - uses: actions/setup-python@pinned\n",
        "      - run: print(1)\n        shell: python\n",
        "      - run: echo ok\n        shell: '${{ matrix.shell }}'\n",
        "      - run: echo ok\n        shell: pwsh\n",
    ] {
        assert!(!violations(
            ".github/workflows/ci.yml",
            false,
            format!("{prefix}{step}").as_bytes()
        )
        .is_empty());
    }
    for source in [
        "jobs: {p: {runs-on: windows-latest, steps: [{run: echo ok}]}}",
        "jobs: {p: {uses: './.github/workflows/other.yml'}}",
        "jobs: {p: {runs-on: ubuntu-latest, container: python:3, steps: [{run: echo ok}]}}",
        "jobs: {p: {runs-on: ubuntu-latest, defaults: {run: {shell: python}}, steps: [{run: echo ok}]}}",
    ] {
        assert!(!violations(".github/workflows/ci.yaml", false, source.as_bytes()).is_empty(), "{source}");
    }
    assert!(violations("docs/history.yaml", false, b"command: python3 old.py").is_empty());
}

#[test]
fn workflow_malformed_steps_refuse() {
    for step in [
        "null",
        "'python3 x'",
        "[]",
        "{}",
        "{name: data}",
        "{run: echo, uses: owner/action@pin}",
    ] {
        let source = format!("jobs: {{p: {{runs-on: ubuntu-latest, steps: [{step}]}}}}");
        assert!(
            !violations(".github/workflows/ci.yml", false, source.as_bytes()).is_empty(),
            "{step}"
        );
    }
}

#[test]
fn child_process_references_and_bounded_aliases_preserve_api_kinds() {
    for source in [
        "const cp = require ('child_process'); const run = cp.spawnSync; run('ruby');",
        "const cp = require('child_process'); (cp.exec)('ruby x');",
        "const run = require('child_process').spawnSync; (run)('ruby');",
        "const cp = require('child_process'); const {exec:run} = cp; run('ruby x');",
        "const cp = require('child_process'); const {exec:run = fallback} = cp; run('ruby x');",
        "const run = require(/* source */ 'child_process').exec; run('echo ok; python3 x');",
        "const cp = require('child_process'); const other = cp; const run = other['execSync']; run('ruby x');",
        "let run; run = require('child_process').spawnSync; const again = run; again('python3');",
        "require('child_process').exec('ruby x');",
        "const cp = require('child_process'); const run = cp[key]; run('echo');",
        "const cp = require('child_process'); const run = cp.spawnSync.bind(cp); run('ruby');",
    ] {
        assert!(!violations("tool.mjs", false, source.as_bytes()).is_empty(), "{source}");
    }
    for source in [
        "const cp = require('child_process'); const run = cp.spawnSync; run('sh', ['-c','echo','python3']);",
        "const cp = require('child_process'); const run = cp.exec; run('echo python3');",
        "const cp = require('foreign'); const run = cp.exec; run('ruby x');",
        "const old = \"const run = cp.spawnSync; run('ruby')\";",
    ] {
        assert!(violations("tool.mjs", false, source.as_bytes()).is_empty(), "{source}");
    }
    let mut source = String::from("const cp = require('child_process'); const a0 = a1;");
    for i in 1..19 {
        source.push_str(&format!("const a{i} = a{};", i + 1));
    }
    source.push_str("const a19 = cp.exec; a0('ruby x');");
    assert!(!violations("tool.mjs", false, source.as_bytes()).is_empty());
}

#[test]
fn packaged_documentation_is_data_but_headers_and_opaque_programs_refuse() {
    use adl_ci_contracts::languages::check_package;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("README.md"),
        "# History\n```rust\nCommand::new(\"ruby\");\n```\n```sh\npython3 old.py\n```\n",
    )
    .unwrap();
    assert!(check_package(dir.path()).is_ok());
    std::fs::write(dir.path().join("renamed.md"), "#!/usr/bin/ruby\nputs 1\n").unwrap();
    assert!(check_package(dir.path()).is_err());
    std::fs::remove_file(dir.path().join("renamed.md")).unwrap();
    for magic in [b"\x7fELF", b"\xca\xfe\xba\xbf", b"\xbf\xba\xfe\xca"] {
        std::fs::write(dir.path().join("opaque"), magic).unwrap();
        assert!(check_package(dir.path()).is_err());
    }
    assert!(!violations(
        "tool.cjs",
        false,
        b"require('child_process').exec('ruby x');"
    )
    .is_empty());
    assert!(!violations("tool.ps1", false, b"Write-Output 'data'").is_empty());
}

#[test]
fn parenthesized_string_literals_keep_their_execution_positions() {
    for source in [
        r#"fn main(){Command::new(("git")).args([("status")]).status();}"#,
        r#"fn main(){Command::new("echo").arg((("ruby"))).output();}"#,
    ] {
        assert!(violations("source.rs", false, source.as_bytes()).is_empty());
    }
    for source in [
        r#"fn main(){Command::new(("python3")).status();}"#,
        r#"fn main(){Command::new(("bash")).args([("-c"),("ruby -e 'puts 1'")]).status();}"#,
    ] {
        assert!(!violations("source.rs", false, source.as_bytes()).is_empty());
    }
}
