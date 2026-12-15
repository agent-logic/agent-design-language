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
fn command(expr: &Expr) -> Option<Vec<Option<String>>> {
    match expr {
        Expr::Paren(value) => command(&value.expr),
        Expr::Group(value) => command(&value.expr),
        Expr::Call(call) => {
            if let Expr::Path(path) = call.func.as_ref() {
                let names: Vec<_> = path
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect();
                if names.ends_with(&["Command".into(), "new".into()]) {
                    return Some(vec![call.args.first().and_then(literal)]);
                }
            }
            None
        }
        Expr::MethodCall(call) => {
            let mut args = command(&call.receiver)?;
            if call.method == "args_clear" {
                args.truncate(1);
            } else if call.method == "arg" {
                args.push(call.args.first().and_then(literal));
            } else if call.method == "args" {
                let mut value = call.args.first();
                if let Some(Expr::Reference(reference)) = value {
                    value = Some(&reference.expr);
                }
                if let Some(Expr::Array(array)) = value {
                    args.extend(array.elems.iter().map(literal));
                } else {
                    args.push(None);
                }
            }
            Some(args)
        }
        _ => None,
    }
}
struct Guard {
    findings: Vec<String>,
}
impl Guard {
    // Visit argument expressions even when a complete receiver chain was classified:
    // nested commands used to construct an argument are independent launches.
    fn chain_arguments(&mut self, expr: &Expr) {
        match expr {
            Expr::Paren(value) => self.chain_arguments(&value.expr),
            Expr::Group(value) => self.chain_arguments(&value.expr),
            Expr::MethodCall(call) => {
                self.chain_arguments(&call.receiver);
                for arg in &call.args {
                    self.visit_expr(arg);
                }
            }
            Expr::Call(call) => {
                for arg in &call.args {
                    self.visit_expr(arg);
                }
            }
            _ => self.visit_expr(expr),
        }
    }
}
impl<'ast> Visit<'ast> for Guard {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(args) = command(&Expr::Call(call.clone())) {
            self.findings
                .extend(crate::language_shell::inspect_process(&args));
        }
        syn::visit::visit_expr_call(self, call);
    }
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let expr = Expr::MethodCall(call.clone());
        if let Some(args) = command(&expr) {
            self.findings
                .extend(crate::language_shell::inspect_process(&args));
            self.chain_arguments(&expr);
        } else {
            syn::visit::visit_expr_method_call(self, call);
        }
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
