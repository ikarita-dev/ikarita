//! The pattern `axum-route` (04d, "Axum routes"): each method call
//! `.route(<path>, <method router>)`, with the prefixes of the `.nest`
//! calls around it in the same expression.

use syn::visit::{self, Visit};
use syn::{Expr, ExprMethodCall};

use ikarita_model::{Budget, Gives, Interface, PatternFound, PatternItem, Place};

use super::syntax::{line_of, string_of};
use super::{RustFile, RustPattern, RustUnit, Search};

/// The entry of a path or a prefix that is not a string literal.
pub(crate) const NOT_LITERAL: &str = "Axum routes or prefixes that are not a string literal";

/// The entry of a method router that is not written in the call.
pub(crate) const UNREADABLE: &str = "Axum routes with a method router that the map cannot read";

/// The method names of a method router and their words.
const METHODS: [(&str, &str); 10] = [
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("delete", "DELETE"),
    ("patch", "PATCH"),
    ("head", "HEAD"),
    ("options", "OPTIONS"),
    ("trace", "TRACE"),
    ("connect", "CONNECT"),
    ("any", "ANY"),
];

pub(crate) struct AxumRoute;

impl RustPattern for AxumRoute {
    fn id(&self) -> &'static str {
        "axum-route"
    }

    fn gives(&self) -> Gives {
        Gives::Entry(Interface::Rest)
    }

    fn library(&self) -> &'static str {
        "axum"
    }

    fn search(&self, budget: Budget) -> Box<dyn Search> {
        Box::new(AxumSearch {
            found: PatternFound::default(),
            budget,
            stopped: false,
        })
    }
}

/// The search of the routes of a crate: what it found, its budget, and
/// whether it stopped at the end of the budget.
struct AxumSearch {
    found: PatternFound,
    budget: Budget,
    stopped: bool,
}

impl Search for AxumSearch {
    fn file(&mut self, file: &RustFile<'_>) {
        // The prefixes of one file end in it: each `.nest` call is one
        // expression.
        let mut routes = Routes {
            path: file.path,
            prefix: String::new(),
            literal_prefixes: 0,
            found: std::mem::take(&mut self.found),
            budget: &mut self.budget,
            stopped: self.stopped,
        };
        routes.visit_file(file.syntax);
        self.found = routes.found;
        self.stopped = routes.stopped;
    }

    fn end(self: Box<Self>, _: &RustUnit) -> (PatternFound, Budget) {
        (self.found, self.budget)
    }
}

struct Routes<'a> {
    path: &'a str,
    /// The joined prefixes of the `.nest` calls around the code, each
    /// without one `/` at its end.
    prefix: String,
    /// How many string literal prefixes are around the code.
    literal_prefixes: usize,
    found: PatternFound,
    budget: &'a mut Budget,
    stopped: bool,
}

/// The word of the method of each call of the chain of a method router,
/// in the order of the chain; `None` when the chain is not written in
/// the call.
fn method_words(router: &Expr) -> Option<Vec<&'static str>> {
    let mut words = Vec::new();
    let mut at = router;
    loop {
        match at {
            Expr::MethodCall(call) => {
                if let Some(word) = word_of(&call.method.to_string()) {
                    words.push(word);
                }
                at = &call.receiver;
            }
            Expr::Call(call) => {
                let Expr::Path(function) = call.func.as_ref() else {
                    return None;
                };
                let last = function.path.segments.last()?;
                words.push(word_of(&last.ident.to_string())?);
                words.reverse();
                return Some(words);
            }
            Expr::Group(group) => at = &group.expr,
            Expr::Paren(paren) => at = &paren.expr,
            _ => return None,
        }
    }
}

fn word_of(method: &str) -> Option<&'static str> {
    METHODS
        .iter()
        .find(|(name, _)| *name == method)
        .map(|(_, word)| *word)
}

impl Routes<'_> {
    fn entry(&mut self, text: &str, line: u32) {
        self.found.entry(text, Place::line(self.path, line));
    }

    fn route(&mut self, call: &ExprMethodCall) {
        let line = line_of(call.method.span());
        let (Some(path), Some(router)) = (call.args.first(), call.args.get(1)) else {
            return;
        };
        let Some((path, path_line)) = string_of(path) else {
            self.entry(NOT_LITERAL, line);
            return;
        };
        let Some(words) = method_words(router) else {
            self.entry(UNREADABLE, line);
            return;
        };
        let full_path = if path == "/" && self.literal_prefixes > 0 && !self.prefix.is_empty() {
            self.prefix.clone()
        } else {
            format!("{}{path}", self.prefix)
        };
        for word in words {
            if !self.budget.item(word.len() + 1 + full_path.len()) {
                self.stopped = true;
                return;
            }
            self.found.items.push(PatternItem {
                label: format!("{word} {full_path}"),
                place: Place::line(self.path, path_line),
            });
        }
    }

    fn nest(&mut self, call: &ExprMethodCall) {
        self.visit_expr(&call.receiver);
        let (Some(prefix), Some(router)) = (call.args.first(), call.args.get(1)) else {
            return;
        };
        self.visit_expr(prefix);
        let before = self.prefix.len();
        let literal = string_of(prefix);
        match &literal {
            Some((text, _)) => {
                if !self.budget.bytes(text.len()) {
                    self.stopped = true;
                    return;
                }
                self.prefix.push_str(text.strip_suffix('/').unwrap_or(text));
                self.literal_prefixes += 1;
            }
            None => self.entry(NOT_LITERAL, line_of(call.method.span())),
        }
        self.visit_expr(router);
        self.prefix.truncate(before);
        if literal.is_some() {
            self.literal_prefixes -= 1;
        }
    }
}

impl<'ast> Visit<'ast> for Routes<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if self.stopped {
            return;
        }
        let method = call.method.to_string();
        if call.args.len() == 2 && method == "nest" {
            self.nest(call);
            return;
        }
        if call.args.len() == 2 && method == "route" {
            self.route(call);
        }
        visit::visit_expr_method_call(self, call);
    }
}

#[cfg(test)]
mod tests;
