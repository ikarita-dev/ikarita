//! The pattern `worker-router` (04d, "worker::Router routes", D364): a
//! chain of method calls whose first receiver is `Router::new()` or
//! `Router::with_data(<data>)`. Each call of the table with two arguments
//! gives one route, `<WORD> <path>`; the other calls (`.run(req, env)`)
//! are skipped. The second argument is the handler: when it is a path,
//! the step after the item holds it, and the reader moves the route to the
//! module of the handler (D365).

use syn::visit::{self, Visit};
use syn::{Expr, ExprMethodCall};

use ikarita_model::{Budget, Gives, Interface, NotLookedFor, PatternFound, PatternItem, Place};

use super::summary::replay_with_handlers;
use super::syntax::{line_of, string_of};
use super::{Handlers, RustPattern, RustUnit, Step, Summary};
use crate::code::path_of;

/// The entry of a route whose path is not a string literal.
pub(crate) const NOT_LITERAL: &str = "worker::Router routes that are not a string literal";

/// The methods of `worker::Router` that add a route, and their words. Each
/// has a form with `_async` too, with the same word.
const METHODS: [(&str, &str); 11] = [
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("patch", "PATCH"),
    ("delete", "DELETE"),
    ("head", "HEAD"),
    ("options", "OPTIONS"),
    ("connect", "CONNECT"),
    ("trace", "TRACE"),
    ("on", "ANY"),
    ("or_else_any_method", "ANY"),
];

pub(crate) struct WorkerRouter;

impl RustPattern for WorkerRouter {
    fn id(&self) -> &'static str {
        "worker-router"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Rest)
    }

    fn library(&self) -> &'static str {
        "worker"
    }

    fn summary(&self, path: &str, syntax: &syn::File) -> Summary {
        let mut budget = Budget::default();
        let mut routes = Routes {
            path,
            steps: Vec::new(),
            budget: &mut budget,
            stopped: false,
        };
        routes.visit_file(syntax);
        let mut steps = routes.steps;
        if routes.stopped {
            steps.push(Step::End);
        }
        Summary::Steps(steps)
    }

    fn found(&self, unit: &RustUnit, summaries: Vec<Summary>, budget: &mut Budget) -> PatternFound {
        self.found_with_handlers(unit, summaries, budget).0
    }

    fn found_with_handlers(
        &self,
        _unit: &RustUnit,
        summaries: Vec<Summary>,
        budget: &mut Budget,
    ) -> (PatternFound, Handlers) {
        replay_with_handlers(summaries, budget)
    }
}

/// The word of a method of the table, with or without `_async`.
fn word_of(method: &str) -> Option<&'static str> {
    let name = method.strip_suffix("_async").unwrap_or(method);
    METHODS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, word)| *word)
}

/// True for a call `…Router::new()` or `…Router::with_data(<one>)`.
fn is_new_router(expr: &Expr) -> bool {
    let Expr::Call(call) = expr else {
        return false;
    };
    let Expr::Path(function) = call.func.as_ref() else {
        return false;
    };
    let segments = &function.path.segments;
    let mut last_two = segments.iter().rev().take(2);
    let (Some(last), Some(router)) = (last_two.next(), last_two.next()) else {
        return false;
    };
    router.ident == "Router"
        && ((last.ident == "new" && call.args.is_empty())
            || (last.ident == "with_data" && call.args.len() == 1))
}

/// The routes of one file, as the steps of the budget.
struct Routes<'a> {
    path: &'a str,
    steps: Vec<Step>,
    budget: &'a mut Budget,
    stopped: bool,
}

impl Routes<'_> {
    /// One call of a chain from a new router.
    fn route(&mut self, call: &ExprMethodCall) {
        let Some(word) = word_of(&call.method.to_string()) else {
            return;
        };
        let (Some(path), Some(handler), 2) = (call.args.first(), call.args.get(1), call.args.len())
        else {
            return;
        };
        let Some((path, path_line)) = string_of(path) else {
            self.steps.push(Step::Entry(NotLookedFor {
                text: NOT_LITERAL.to_owned(),
                place: Some(Place::line(self.path, line_of(call.method.span()))),
            }));
            return;
        };
        if !self.budget.item(word.len() + 1 + path.len()) {
            self.stopped = true;
            return;
        }
        self.steps.push(Step::Item(PatternItem {
            label: format!("{word} {path}"),
            place: Place::line(self.path, path_line),
        }));
        if let Expr::Path(handler) = handler
            && handler.qself.is_none()
        {
            self.steps.push(Step::Handler(path_of(&handler.path)));
        }
    }
}

impl<'ast> Visit<'ast> for Routes<'_> {
    /// The outermost call of a chain: the chain is walked one time, from
    /// its first receiver, so a long chain costs its length.
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if self.stopped {
            return;
        }
        let mut chain = vec![call];
        let mut base = call.receiver.as_ref();
        while let Expr::MethodCall(inner) = base {
            chain.push(inner);
            base = inner.receiver.as_ref();
        }
        let router = is_new_router(base);
        self.visit_expr(base);
        for link in chain.into_iter().rev() {
            if router && !self.stopped {
                self.route(link);
            }
            for argument in &link.args {
                self.visit_expr(argument);
            }
        }
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        if !self.stopped {
            visit::visit_expr(self, expr);
        }
    }
}

#[cfg(test)]
mod tests;
