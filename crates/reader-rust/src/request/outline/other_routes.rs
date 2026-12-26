//! The route calls of axum that the reader does not know (33d, "The routes"): the map must say that an address can be missing.

use syn::{Expr, ExprCall, ExprMethodCall};

use super::around::names_of;
use super::text::text_of;
use super::{Text, TextPart};
use crate::request::words::{ROUTER, verb};
use crate::source::unraw;

/// The other methods of `Router` with a path as their first argument: the
/// fixed entry of each axum app names them (04d).
const NAMED: [&str; 1] = ["route_service"];

/// True for a call on a router that makes a route in a form that the reader
/// does not know: `.typed_get(f)`, or `.page("/a", get(f))`.
pub(super) fn is_other_route(call: &ExprMethodCall) -> bool {
    let name = unraw(&call.method);
    if ROUTER.contains(&name.as_str()) || NAMED.contains(&name.as_str()) {
        return false;
    }
    match call.args.len() {
        1 => name.strip_prefix("typed_").and_then(verb).is_some(),
        2 => {
            let path = call.args.first().and_then(|path| text_of(path, false));
            path.is_some_and(|path| starts_as_path(&path)) && is_router(&call.receiver)
        }
        _ => false,
    }
}

/// True for `Resource::named("users")` of axum-extra.
pub(super) fn is_resource(call: &ExprCall) -> bool {
    let Expr::Path(path) = call.func.as_ref() else {
        return false;
    };
    let names = names_of(&path.path);
    call.args.len() == 1
        && matches!(names.as_slice(), [.., own, last] if own == "Resource" && last == "named")
}

fn starts_as_path(text: &Text) -> bool {
    matches!(text.first(), Some(TextPart::Fixed(first)) if first.starts_with('/'))
}

/// True for a chain of calls that starts with `Router::new()`, or that has a
/// method of a router.
fn is_router(mut expr: &Expr) -> bool {
    while let Expr::MethodCall(call) = expr {
        let name = unraw(&call.method);
        if name.starts_with("route") && ROUTER.contains(&name.as_str()) {
            return true;
        }
        expr = &call.receiver;
    }
    let Expr::Call(call) = expr else {
        return false;
    };
    let Expr::Path(path) = call.func.as_ref() else {
        return false;
    };
    let names = names_of(&path.path);
    matches!(names.as_slice(), [.., own, last] if own.ends_with("Router") && last == "new")
}
