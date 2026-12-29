use std::collections::BTreeSet;
use syn::{ext::IdentExt, visit::Visit, Expr, ExprCall, ExprMethodCall, Lit, UseTree};

#[derive(Default)]
struct CommandTypes {
    aliases: BTreeSet<String>,
    namespace_shadowed: bool,
}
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
            .is_some_and(|s| self.named(&s.ident.unraw().to_string()))
    }
    fn named(&self, name: &str) -> bool {
        name == "Command" || self.aliases.contains(name)
    }
    fn constructor(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Paren(value) => self.constructor(&value.expr),
            Expr::Group(value) => self.constructor(&value.expr),
            Expr::Path(value)
                if value
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident.unraw() == "new") =>
            {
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
        if matches!(tree, UseTree::Glob(_)) {
            self.namespace_shadowed = true;
        }
        if matches!(tree,UseTree::Name(v) if v.ident.unraw()=="std")
            || matches!(tree,UseTree::Rename(v) if v.rename.unraw()=="std")
        {
            self.namespace_shadowed = true;
        }
        match tree {
            UseTree::Path(value) => self.imports(&value.tree),
            UseTree::Group(value) => {
                for tree in &value.items {
                    self.imports(tree);
                }
            }
            UseTree::Rename(value) if self.named(&value.ident.unraw().to_string()) => {
                self.aliases.insert(value.rename.unraw().to_string());
            }
            _ => {}
        }
    }
}
impl<'ast> Visit<'ast> for CommandTypes {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if item.ident.unraw() == "std" {
            self.namespace_shadowed = true;
        }
        syn::visit::visit_item_mod(self, item);
    }
    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        if item
            .rename
            .as_ref()
            .is_some_and(|(_, n)| n.unraw() == "std")
        {
            self.namespace_shadowed = true;
        }
    }
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.imports(&item.tree);
    }
    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        if self.contains_type(&item.ty) {
            self.aliases.insert(item.ident.unraw().to_string());
        }
        syn::visit::visit_item_type(self, item);
    }
}
fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Paren(v) => literal(&v.expr),
        Expr::Group(v) => literal(&v.expr),
        Expr::Lit(x) => match &x.lit {
            Lit::Str(x) => Some(x.value()),
            _ => None,
        },
        _ => None,
    }
}
fn program(
    expr: &Expr,
    types: &CommandTypes,
    cargo: Option<&crate::language_cargo::DeclaredBins>,
) -> Option<String> {
    if let Some(s) = literal(expr) {
        return Some(s);
    }
    match expr {
        Expr::Paren(v) => program(&v.expr, types, cargo),
        Expr::Group(v) => program(&v.expr, types, cargo),
        Expr::Macro(v) if !types.namespace_shadowed => {
            let path = &v.mac.path;
            if path.leading_colon.is_none()
                || path.segments.len() != 2
                || path.segments[0].ident.unraw() != "std"
                || path.segments[1].ident.unraw() != "env"
                || path
                    .segments
                    .iter()
                    .any(|s| !matches!(s.arguments, syn::PathArguments::None))
            {
                return None;
            }
            let name = syn::parse2::<syn::LitStr>(v.mac.tokens.clone())
                .ok()?
                .value();
            let name = name.strip_prefix("CARGO_BIN_EXE_")?;
            cargo.filter(|c| c.contains(name)).map(|_| name.to_owned())
        }
        _ => None,
    }
}
fn command(
    expr: &Expr,
    types: &CommandTypes,
    cargo: Option<&crate::language_cargo::DeclaredBins>,
) -> Option<Vec<Option<String>>> {
    match expr {
        Expr::Paren(value) => command(&value.expr, types, cargo),
        Expr::Group(value) => command(&value.expr, types, cargo),
        Expr::Call(call) => {
            if types.constructor(&call.func) {
                return Some(vec![call
                    .args
                    .first()
                    .and_then(|v| program(v, types, cargo))]);
            }
            None
        }
        Expr::MethodCall(call) => {
            let mut args = command(&call.receiver, types, cargo)?;
            let method = call.method.unraw().to_string();
            if method == "args_clear" {
                args.truncate(1);
            } else if method == "arg" {
                args.push(call.args.first().and_then(literal));
            } else if method == "args" {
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
    cargo: Option<&'a crate::language_cargo::DeclaredBins>,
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
                        .any(|m| call.method.unraw() == *m)
                        || terminal(&call.receiver)
                }
                _ => false,
            }
        }
        if terminal(expr) {
            return;
        }
        if command(expr, self.types, self.cargo).is_some() {
            self.findings
                .push("stored Rust process builder requires classification".into());
            return;
        }
        // Aggregate/wrapper syntax does not erase a builder's escape boundary.
        // This is conservative refusal, not name resolution of the wrapper.
        match expr {
            Expr::Paren(v) => self.stored_builder(&v.expr),
            Expr::Group(v) => self.stored_builder(&v.expr),
            Expr::Reference(v) => self.stored_builder(&v.expr),
            Expr::Try(v) => self.stored_builder(&v.expr),
            Expr::Await(v) => self.stored_builder(&v.base),
            Expr::Cast(v) => self.stored_builder(&v.expr),
            Expr::Field(v) => self.stored_builder(&v.base),
            Expr::Index(v) => {
                self.stored_builder(&v.expr);
                self.stored_builder(&v.index);
            }
            Expr::Array(v) => {
                for value in &v.elems {
                    self.stored_builder(value);
                }
            }
            Expr::Tuple(v) => {
                for value in &v.elems {
                    self.stored_builder(value);
                }
            }
            Expr::Call(v) => {
                for value in &v.args {
                    self.stored_builder(value);
                }
            }
            Expr::MethodCall(v) => {
                self.stored_builder(&v.receiver);
                for value in &v.args {
                    self.stored_builder(value);
                }
            }
            _ => {}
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
fn macro_finding(
    mac: &syn::Macro,
    types: &CommandTypes,
    token_limit: usize,
    depth_limit: usize,
) -> Option<&'static str> {
    let buffer = syn::buffer::TokenBuffer::new2(mac.tokens.clone());
    let mut pending = vec![(buffer.begin(), 0usize)];
    let mut count = 0usize;
    while let Some((mut cursor, depth)) = pending.pop() {
        if depth > depth_limit {
            return Some("Rust macro inspection bound requires classification");
        }
        while !cursor.eof() {
            count += 1;
            if count > token_limit {
                return Some("Rust macro inspection bound requires classification");
            }
            if let Some((_, next)) = cursor.literal() {
                cursor = next;
            } else if let Some((ident, next)) = cursor.ident() {
                if types.named(&ident.unraw().to_string()) {
                    return Some("Rust macro process reference requires classification");
                }
                cursor = next;
            } else if let Some((inside, _, _, next)) = cursor.any_group() {
                pending.push((inside, depth + 1));
                cursor = next;
            } else if let Some((_, next)) = cursor.token_tree() {
                cursor = next;
            } else {
                break;
            }
        }
    }
    None
}
impl<'ast> Visit<'ast> for Guard<'_> {
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(finding) = macro_finding(mac, self.types, 500_000, 256) {
            self.findings.push(finding.into());
        }
    }
    fn visit_block(&mut self, block: &'ast syn::Block) {
        if let Some(syn::Stmt::Expr(expr, None)) = block.stmts.last() {
            self.stored_builder(expr);
        }
        syn::visit::visit_block(self, block);
    }
    fn visit_expr_return(&mut self, expr: &'ast syn::ExprReturn) {
        if let Some(value) = &expr.expr {
            self.stored_builder(value);
        }
        syn::visit::visit_expr_return(self, expr);
    }
    fn visit_expr_closure(&mut self, expr: &'ast syn::ExprClosure) {
        self.stored_builder(&expr.body);
        syn::visit::visit_expr_closure(self, expr);
    }
    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.stored_builder(&arm.body);
        syn::visit::visit_arm(self, arm);
    }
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
        if let Some(args) = command(&Expr::Call(call.clone()), self.types, self.cargo) {
            self.findings
                .extend(crate::language_shell::inspect_process(&args));
            for arg in &call.args {
                self.visit_expr(arg);
            }
        } else {
            for arg in &call.args {
                self.stored_builder(arg);
            }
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
        if let Some(args) = command(&expr, self.types, self.cargo) {
            self.findings
                .extend(crate::language_shell::inspect_process(&args));
            self.chain_arguments(&expr);
        } else {
            for arg in &call.args {
                self.stored_builder(arg);
            }
            syn::visit::visit_expr_method_call(self, call);
        }
    }
}
pub fn inspect(source: &str) -> Vec<String> {
    inspect_with_cargo(source, None)
}
pub(crate) fn inspect_with_cargo(
    source: &str,
    cargo: Option<&crate::language_cargo::DeclaredBins>,
) -> Vec<String> {
    match syn::parse_file(source) {
        Ok(file) => {
            let mut types = CommandTypes::default();
            // Monotone aliases are bounded by the finite declarations in this file.
            // Scope shadowing may require review; it never grants an exemption.
            loop {
                let before = types.aliases.len();
                types.visit_file(&file);
                if types.aliases.len() == before {
                    break;
                }
            }
            let mut guard = Guard {
                findings: Vec::new(),
                types: &types,
                cargo,
            };
            guard.visit_file(&file);
            guard.findings
        }
        Err(_) => vec!["Rust source could not be classified".into()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn macro_bounds_refuse_without_large_fixtures() {
        let types = CommandTypes::default();
        let tokens: syn::ExprMacro = syn::parse_quote!(fixture!("one" "two" "three"));
        assert!(macro_finding(&tokens.mac, &types, 3, 2).is_none());
        assert_eq!(
            macro_finding(&tokens.mac, &types, 2, 2),
            Some("Rust macro inspection bound requires classification")
        );
        let groups: syn::ExprMacro = syn::parse_quote!(fixture!((())));
        assert!(macro_finding(&groups.mac, &types, 10, 2).is_none());
        assert_eq!(
            macro_finding(&groups.mac, &types, 10, 1),
            Some("Rust macro inspection bound requires classification")
        );
    }
}
