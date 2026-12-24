//! The path where Rust code serves a folder (28a, D719): the pieces of a mount, and the calls in the value that a mount gets.

use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall};

/// A line and a column.
pub(super) type Spot = (usize, usize);

/// The path of a mount with its prefix: `/a` and `/b` give `/a/b`.
pub(super) fn mounted(prefix: &[String], path: &str) -> String {
    let mut whole = String::new();
    for piece in prefix.iter().map(String::as_str).chain([path]) {
        let piece = piece.trim_matches('/');
        if !piece.is_empty() {
            whole.push('/');
            whole.push_str(piece);
        }
    }
    if whole.is_empty() {
        "/".to_owned()
    } else {
        whole
    }
}

/// The start of a function name.
pub(super) fn spot(call: &ExprCall) -> Option<Spot> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let start = function.path.segments.last()?.ident.span().start();
    Some((start.line, start.column))
}

/// The calls and the names in an expression.
#[derive(Default)]
pub(super) struct Spots {
    pub(super) found: Vec<Spot>,
    pub(super) names: Vec<String>,
}

impl<'a> Visit<'a> for Spots {
    fn visit_expr_call(&mut self, call: &'a ExprCall) {
        self.found.extend(spot(call));
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'a ExprMethodCall) {
        // A mount inside has its own path.
        if !matches!(
            call.method.to_string().as_str(),
            "nest_service" | "route_service" | "nest" | "mount"
        ) {
            visit::visit_expr_method_call(self, call);
        }
    }

    fn visit_expr_path(&mut self, path: &'a syn::ExprPath) {
        if let Some(name) = path.path.get_ident() {
            self.names.push(name.to_string());
        }
    }
}

/// The path of the `scope("/a")` that starts a chain of method calls.
pub(super) fn scope_of(mut receiver: &Expr) -> Option<&Expr> {
    while let Expr::MethodCall(call) = receiver {
        receiver = &call.receiver;
    }
    let Expr::Call(call) = receiver else {
        return None;
    };
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    (function.path.segments.last()?.ident == "scope").then(|| call.args.first())?
}
