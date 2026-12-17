//! The head of an expression (22a, "The request rule"): its address at
//! the start, through a format string, `+`, `unwrap_or`, the first
//! argument of a call or a macro, a method call on a value, and the
//! bindings of the function and of the scope, at most 4 names.

use std::collections::HashSet;

use syn::punctuated::Punctuated;
use syn::{Expr, Lit, Macro, Token};

use super::{Spot, Walk, format_start, macro_strings, spot};
use crate::code::env;

/// The most names that one head follows (22a, "A binding").
const NAMES: usize = 4;

/// The macros whose first string is a format string (22a).
const FORMATS: [&str; 2] = ["format", "format_args"];

/// The head of an expression: its fixed start, whether the expression is
/// that text and nothing more, the string that gave it, or the variable
/// that it reads.
pub(super) struct Head {
    pub start: String,
    pub complete: bool,
    pub origin: Option<Spot>,
    pub variable: Option<String>,
}

fn open(mut head: Head) -> Head {
    head.complete = false;
    head
}

fn variable(name: String) -> Head {
    Head {
        start: String::new(),
        complete: false,
        origin: None,
        variable: Some(name),
    }
}

impl Walk<'_> {
    /// The value of a name: in the innermost function, then in the scope.
    fn binding(&self, name: &str) -> Option<&Expr> {
        self.functions
            .last()
            .and_then(|locals| locals.get(name))
            .or_else(|| self.top.get(name))
            .copied()
    }

    fn name(&self, name: String, names: &mut HashSet<String>) -> Option<Head> {
        if names.len() >= NAMES || !names.insert(name.clone()) {
            return None;
        }
        let value = self.binding(&name)?;
        self.head(value, names)
    }

    pub(super) fn head(&self, expr: &Expr, names: &mut HashSet<String>) -> Option<Head> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(Head {
                    start: text.value(),
                    complete: true,
                    origin: Some(spot(text)),
                    variable: None,
                }),
                _ => None,
            },
            Expr::Macro(mac) => self.macro_head(&mac.mac, names),
            Expr::Binary(binary) if matches!(binary.op, syn::BinOp::Add(_)) => {
                self.head(&binary.left, names).map(open)
            }
            Expr::Call(call) => {
                if let Some(read) = env::of_call(call) {
                    return read.name.map(variable);
                }
                self.head(call.args.first()?, names)
            }
            Expr::MethodCall(call) => {
                if let Some(read) = env::of_method(call) {
                    return read.name.map(variable);
                }
                if call.method == "unwrap_or" {
                    return self.head(call.args.first()?, names);
                }
                self.head(&call.receiver, names)
            }
            Expr::Paren(inner) => self.head(&inner.expr, names),
            Expr::Group(inner) => self.head(&inner.expr, names),
            Expr::Reference(inner) => self.head(&inner.expr, names),
            Expr::Try(inner) => self.head(&inner.expr, names),
            Expr::Await(inner) => self.head(&inner.base, names),
            Expr::Cast(inner) => self.head(&inner.expr, names),
            Expr::Path(path) if path.qself.is_none() => {
                let ident = path.path.get_ident()?;
                self.name(ident.to_string(), names)
            }
            _ => None,
        }
    }

    /// The head of a macro: a format string with its first substitution,
    /// or the first argument of another macro.
    fn macro_head(&self, mac: &Macro, names: &mut HashSet<String>) -> Option<Head> {
        let name = mac.path.segments.last()?.ident.to_string();
        let list = mac
            .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
            .ok()?;
        if !FORMATS.contains(&name.as_str()) {
            return self.head(list.first()?, names);
        }
        let text = macro_strings(&mac.tokens).into_iter().next()?;
        let value = text.value();
        let (start, complete, inside) = format_start(&value);
        if !start.is_empty() || complete {
            return Some(Head {
                start,
                complete,
                origin: Some(spot(&text)),
                variable: None,
            });
        }
        let argument = inside.unwrap_or_default();
        let argument = argument.split(':').next().unwrap_or_default().trim();
        if argument.is_empty() {
            return self.head(list.iter().nth(1)?, names).map(open);
        }
        let named = list.iter().skip(1).find_map(|expr| match expr {
            Expr::Assign(assign) => match &*assign.left {
                Expr::Path(path) if path.path.is_ident(argument) => Some(&*assign.right),
                _ => None,
            },
            _ => None,
        });
        match named {
            Some(value) => self.head(value, names).map(open),
            None => self.name(argument.to_owned(), names).map(open),
        }
    }
}
