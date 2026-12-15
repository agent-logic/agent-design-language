use std::collections::BTreeSet;
use syn::{visit::Visit, Expr, ExprCall, ExprMethodCall, Lit, UseTree};

#[derive(Default)]
struct CommandTypes(BTreeSet<String>);
impl CommandTypes {
    fn contains_type(&self, ty: &syn::Type) -> bool {
        match ty {
            syn::Type::Path(value) => self.contains(&value.path),
            syn::Type::Paren(value) => self.contains_type(&value.elem),
            syn::Type::Group(value) => self.contains_type(&value.elem),
            _ => false,
        }
    }
    fn contains(&self, path: &syn::Path) -> bool {
        path.segments
            .last()
            .is_some_and(|s| s.ident == "Command" || self.0.contains(&s.ident.to_string()))
    }
    fn constructor(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Paren(value) => self.constructor(&value.expr),
            Expr::Group(value) => self.constructor(&value.expr),
            Expr::Path(value) if value.path.segments.last().is_some_and(|s| s.ident == "new") => {
                if value
                    .qself
                    .as_ref()
                    .is_some_and(|q| self.contains_type(&q.ty))
                {
                    return true;
                }
                let mut receiver = value.path.clone();
                receiver.segments.pop();
                self.contains(&receiver)
            }
            _ => false,
        }
    }
    fn imports(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(value) => self.imports(&value.tree),
            UseTree::Group(value) => {
                for tree in &value.items {
                    self.imports(tree);
                }
            }
            UseTree::Rename(value)
                if value.ident == "Command" || self.0.contains(&value.ident.to_string()) =>
            {
                self.0.insert(value.rename.to_string());
            }
            _ => {}
        }
    }
}
impl<'ast> Visit<'ast> for CommandTypes {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.imports(&item.tree);
    }
    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        if self.contains_type(&item.ty) {
            self.0.insert(item.ident.to_string());
        }
        syn::visit::visit_item_type(self, item);
    }
}
fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(x) => match &x.lit {
            Lit::Str(x) => Some(x.value()),
            _ => None,
        },
        _ => None,
    }
}
fn command(expr: &Expr, types: &CommandTypes) -> Option<Vec<Option<String>>> {
    match expr {
        Expr::Paren(value) => command(&value.expr, types),
        Expr::Group(value) => command(&value.expr, types),
        Expr::Call(call) => {
            if types.constructor(&call.func) {
                return Some(vec![call.args.first().and_then(literal)]);
            }
            None
        }
        Expr::MethodCall(call) => {
            let mut args = command(&call.receiver, types)?;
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
struct Guard<'a> {
    findings: Vec<String>,
    types: &'a CommandTypes,
}
impl Guard<'_> {
    fn stored_builder(&mut self, expr: &Expr) {
        fn terminal(expr: &Expr) -> bool {
            match expr {
                Expr::Paren(value) => terminal(&value.expr),
                Expr::Group(value) => terminal(&value.expr),
                Expr::MethodCall(call) => {
                    ["status", "spawn", "output", "exec"]
                        .iter()
                        .any(|m| call.method == *m)
                        || terminal(&call.receiver)
                }
                _ => false,
            }
        }
        if !terminal(expr) && command(expr, self.types).is_some() {
            self.findings
                .push("stored Rust process builder requires classification".into());
        }
    }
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
impl<'ast> Visit<'ast> for Guard<'_> {
    fn visit_local(&mut self, local: &'ast syn::Local) {
        if let Some(init) = &local.init {
            self.stored_builder(&init.expr);
        }
        syn::visit::visit_local(self, local);
    }
    fn visit_expr_assign(&mut self, assignment: &'ast syn::ExprAssign) {
        self.stored_builder(&assignment.right);
        syn::visit::visit_expr_assign(self, assignment);
    }
    fn visit_field_value(&mut self, field: &'ast syn::FieldValue) {
        self.stored_builder(&field.expr);
        syn::visit::visit_field_value(self, field);
    }
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(args) = command(&Expr::Call(call.clone()), self.types) {
            self.findings
                .extend(crate::language_shell::inspect_process(&args));
            for arg in &call.args {
                self.visit_expr(arg);
            }
        } else {
            syn::visit::visit_expr_call(self, call);
        }
    }
    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        if self.types.constructor(&Expr::Path(path.clone())) {
            self.findings
                .push("Rust process constructor reference requires classification".into());
        }
        syn::visit::visit_expr_path(self, path);
    }
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let expr = Expr::MethodCall(call.clone());
        if let Some(args) = command(&expr, self.types) {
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
            let mut types = CommandTypes::default();
            // Monotone aliases are bounded by the finite declarations in this file.
            // Scope shadowing may require review; it never grants an exemption.
            loop {
                let before = types.0.len();
                types.visit_file(&file);
                if types.0.len() == before {
                    break;
                }
            }
            let mut guard = Guard {
                findings: Vec::new(),
                types: &types,
            };
            guard.visit_file(&file);
            guard.findings
        }
        Err(_) => vec!["Rust source could not be classified".into()],
    }
}
