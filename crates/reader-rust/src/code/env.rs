//! The environment variables that the code reads with a fixed name (21a,
//! "VariableFact"): a call of `env::var`, `env::var_os` or `dotenvy::var`,
//! the macros `env!` and `option_env!`, and the methods `secret` and `var`
//! of the `Env` of the `worker` crate. The name, never its value.

use syn::{Expr, ExprCall, ExprMethodCall, Lit, LitStr, Macro};

use crate::attrs::line;

/// One read of a variable.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct VariableRead {
    /// The name; `None` when the name is not a string literal.
    pub name: Option<String>,
    pub line: u32,
    /// True for a method `secret` or `var`: it counts only in a crate that
    /// uses `worker`.
    pub method: bool,
}

/// The functions whose call reads a variable: the last two names of the
/// path.
const FUNCTIONS: [[&str; 2]; 3] = [["env", "var"], ["env", "var_os"], ["dotenvy", "var"]];

fn literal(expr: &Expr) -> Option<&LitStr> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => Some(text),
            _ => None,
        },
        _ => None,
    }
}

/// A call `env::var("NAME")`, also `std::env::var` and the others.
pub(crate) fn of_call(call: &ExprCall) -> Option<VariableRead> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let names: Vec<String> = function
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let last = names.len().checked_sub(2).map(|at| &names[at..])?;
    if !FUNCTIONS.iter().any(|f| f[0] == last[0] && f[1] == last[1]) {
        return None;
    }
    let at = function.path.segments.first()?.ident.span().start().line;
    Some(match call.args.first().and_then(literal) {
        Some(text) => VariableRead {
            name: Some(text.value()),
            line: line(text.span().start().line),
            method: false,
        },
        None => VariableRead {
            name: None,
            line: line(at),
            method: false,
        },
    })
}

/// A macro `env!("NAME")` or `option_env!("NAME")`.
pub(crate) fn of_macro(mac: &Macro) -> Option<VariableRead> {
    let name = mac.path.get_ident()?.to_string();
    if name != "env" && name != "option_env" {
        return None;
    }
    let text: LitStr = mac
        .parse_body_with(|input: syn::parse::ParseStream<'_>| {
            let text: LitStr = input.parse()?;
            let _: proc_macro2::TokenStream = input.parse()?;
            Ok(text)
        })
        .ok()?;
    Some(VariableRead {
        name: Some(text.value()),
        line: line(text.span().start().line),
        method: false,
    })
}

/// A method `secret("NAME")` or `var("NAME")` with a string literal.
pub(crate) fn of_method(call: &ExprMethodCall) -> Option<VariableRead> {
    let method = call.method.to_string();
    if (method != "secret" && method != "var") || call.args.len() != 1 {
        return None;
    }
    let text = call.args.first().and_then(literal)?;
    Some(VariableRead {
        name: Some(text.value()),
        line: line(text.span().start().line),
        method: true,
    })
}

#[cfg(test)]
mod tests;
