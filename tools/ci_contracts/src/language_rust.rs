use syn::{visit::Visit, Expr, ExprCall, ExprMethodCall, Lit};
fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(x) => match &x.lit {
            Lit::Str(x) => Some(x.value()),
            _ => None,
        },
        _ => None,
    }
}
fn interpreter(value: &str) -> bool {
    let name = value
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(value)
        .trim_end_matches(".exe");
    matches!(name, "ruby" | "jruby" | "pypy" | "pypy3")
        || name
            .strip_prefix("python")
            .is_some_and(|v| v.is_empty() || v.chars().all(|c| c.is_ascii_digit() || c == '.'))
}
fn command(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Call(call) => {
            if let Expr::Path(path) = call.func.as_ref() {
                let names: Vec<_> = path
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect();
                if names.ends_with(&["Command".into(), "new".into()]) {
                    return Some(
                        call.args
                            .first()
                            .and_then(literal)
                            .unwrap_or_else(|| "__unclassified_command_target__".into()),
                    );
                }
            }
            None
        }
        Expr::MethodCall(call) => command(&call.receiver),
        _ => None,
    }
}
struct Guard {
    findings: Vec<String>,
}
impl<'ast> Visit<'ast> for Guard {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(program) = command(&Expr::Call(call.clone())) {
            if program == "__unclassified_command_target__" {
                self.findings
                    .push("dynamic Rust process target requires review".into());
            }
            if interpreter(&program) {
                self.findings.push("Rust interpreter subprocess".into());
            }
        }
        syn::visit::visit_expr_call(self, call);
    }
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if command(&call.receiver).is_some_and(|p| {
            ["env", "sh", "bash", "zsh", "sudo", "command"]
                .contains(&p.rsplit('/').next().unwrap_or(&p))
        }) {
            struct Strings(Vec<String>);
            impl<'a> Visit<'a> for Strings {
                fn visit_lit_str(&mut self, lit: &'a syn::LitStr) {
                    self.0.push(lit.value());
                }
            }
            let mut values = Strings(Vec::new());
            for arg in &call.args {
                values.visit_expr(arg);
            }
            if values.0.iter().any(|s| {
                interpreter(s)
                    || !crate::languages::violations("wrapped.sh", false, s.as_bytes()).is_empty()
            }) {
                self.findings
                    .push("Rust wrapped interpreter subprocess".into());
            }
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}
pub fn inspect(source: &str) -> Vec<String> {
    match syn::parse_file(source) {
        Ok(file) => {
            let mut guard = Guard {
                findings: Vec::new(),
            };
            guard.visit_file(&file);
            guard.findings
        }
        Err(_) => vec!["Rust source could not be classified".into()],
    }
}
