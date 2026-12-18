//! The binding calls of one scope and its string constants (04c,
//! "Binding names"): `env.d1("DB")` gives a name, `env.d1(DB_BINDING)`
//! gives a path that the relations resolve to a string constant (D363).

use syn::{Expr, ExprMethodCall, Lit, Type};

use ikarita_model::StoreKind;

use super::CodePath;
use crate::attrs::line;
use crate::source::unraw;

/// The binding methods of `worker::Env` and their kinds (04c).
const BINDING_METHODS: [(&str, StoreKind); 5] = [
    ("d1", StoreKind::D1),
    ("bucket", StoreKind::R2),
    ("kv", StoreKind::Kv),
    ("queue", StoreKind::Queue),
    ("durable_object", StoreKind::DurableObject),
];

/// One call `<receiver>.<method>(<one argument>)` of a binding method.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BindingCall {
    pub kind: StoreKind,
    pub name: BindingName,
    /// The line of the literal, or of the name of the method when the
    /// argument is not a string literal.
    pub line: u32,
}

/// The argument of a binding call, after one `&` is removed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum BindingName {
    /// A string literal: its text.
    Literal(String),
    /// A path, perhaps a string constant; its line is the line of the
    /// first token of the argument.
    Path(CodePath),
    /// Any other argument.
    Other,
}

impl BindingName {
    /// The text of a literal.
    #[cfg(test)]
    pub(crate) fn literal(&self) -> Option<&str> {
        match self {
            BindingName::Literal(text) => Some(text),
            _ => None,
        }
    }
}

/// The binding call of a method call, when its method is a binding
/// method and it has one argument.
pub(crate) fn binding_call(call: &ExprMethodCall) -> Option<BindingCall> {
    let method = call.method.to_string();
    let kind = BINDING_METHODS
        .iter()
        .find(|(name, _)| *name == method)
        .map(|(_, kind)| *kind)?;
    if call.args.len() != 1 {
        return None;
    }
    let method_line = line(call.method.span().start().line);
    let (argument, first) = match call.args.first()? {
        Expr::Reference(reference) if reference.mutability.is_none() => (
            &*reference.expr,
            Some(line(reference.and_token.span.start().line)),
        ),
        other => (other, None),
    };
    let (name, at) = match argument {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => (
                BindingName::Literal(text.value()),
                line(text.span().start().line),
            ),
            _ => (BindingName::Other, method_line),
        },
        Expr::Path(path) if path.qself.is_none() => {
            let mut code_path = path_of(&path.path);
            if let Some(first) = first {
                code_path.line = first;
            }
            (BindingName::Path(code_path), method_line)
        }
        _ => (BindingName::Other, method_line),
    };
    Some(BindingCall {
        kind,
        name,
        line: at,
    })
}

/// The path as the text writes it, with the line of its first token.
pub(crate) fn path_of(path: &syn::Path) -> CodePath {
    let line = match (&path.leading_colon, path.segments.first()) {
        (Some(colon), _) => line(colon.spans[0].start().line),
        (None, Some(segment)) => line(segment.ident.span().start().line),
        (None, None) => 0,
    };
    CodePath {
        leading_colon: path.leading_colon.is_some(),
        segments: path
            .segments
            .iter()
            .map(|segment| unraw(&segment.ident.to_string()))
            .collect(),
        line,
    }
}

/// The text of `const N: &str = "<text>";` or `static N: &str = …;`:
/// the type is a reference to `str` (any lifetime) and the value a string
/// literal, normal or raw.
pub(crate) fn string_item(ty: &Type, value: &Expr) -> Option<String> {
    let Type::Reference(reference) = ty else {
        return None;
    };
    let Type::Path(inner) = &*reference.elem else {
        return None;
    };
    if inner.qself.is_some() || !inner.path.is_ident("str") {
        return None;
    }
    match value {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => Some(text.value()),
            _ => None,
        },
        _ => None,
    }
}
