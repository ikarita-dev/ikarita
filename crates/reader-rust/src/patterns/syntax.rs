//! What the Rust patterns read in attributes (04d): the path of an
//! attribute, a word or a `key = "literal"` at the top level of its
//! arguments, the names of a derive list, and the line of a token.

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{Attribute, Expr, Lit, Meta};

use crate::attrs::line;

/// The line of the start of a span.
pub(crate) fn line_of(span: Span) -> u32 {
    line(span.start().line)
}

/// The line of an attribute: the line of its `#`.
pub(crate) fn attr_line(attr: &Attribute) -> u32 {
    line_of(attr.pound_token.span)
}

/// True when the path of the attribute is exactly one of the paths.
pub(crate) fn attr_is(attr: &Attribute, paths: &[&[&str]]) -> bool {
    let path = attr.path();
    paths.iter().any(|names| {
        path.leading_colon.is_none()
            && path.segments.len() == names.len()
            && path
                .segments
                .iter()
                .zip(names.iter())
                .all(|(segment, name)| segment.ident == name && segment.arguments.is_none())
    })
}

/// The tokens of the arguments of an attribute: empty for `#[x]` and for
/// `#[x = …]`.
pub(crate) fn arguments(attr: &Attribute) -> TokenStream {
    match &attr.meta {
        Meta::List(list) => list.tokens.clone(),
        _ => TokenStream::new(),
    }
}

/// The value of `key = …` at the top level of some arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeyValue {
    /// No `key = …`.
    Missing,
    /// The value is a string literal with this value.
    Text(String),
    /// The value is not a string literal.
    Other,
}

/// The value of the first `key = …` at the top level of the tokens.
pub(crate) fn key_value(tokens: &TokenStream, key: &str) -> KeyValue {
    let trees: Vec<TokenTree> = tokens.clone().into_iter().collect();
    for (at, tree) in trees.iter().enumerate() {
        let TokenTree::Ident(ident) = tree else {
            continue;
        };
        let starts_part = at == 0 || is_comma(trees.get(at - 1));
        let equals = matches!(trees.get(at + 1), Some(TokenTree::Punct(p)) if p.as_char() == '=');
        if ident != key || !starts_part || !equals {
            continue;
        }
        let value = trees.get(at + 2);
        let ends = is_comma(trees.get(at + 3)) || trees.get(at + 3).is_none();
        return match value {
            Some(TokenTree::Literal(literal)) if ends => match Lit::new(literal.clone()) {
                Lit::Str(text) => KeyValue::Text(text.value()),
                _ => KeyValue::Other,
            },
            _ => KeyValue::Other,
        };
    }
    KeyValue::Missing
}

fn is_comma(tree: Option<&TokenTree>) -> bool {
    matches!(tree, Some(TokenTree::Punct(punct)) if punct.as_char() == ',')
}

/// True when the tokens have the word as one whole part of the list: `x`
/// in `(a, x, b = 1)`.
pub(crate) fn has_word(tokens: &TokenStream, word: &str) -> bool {
    parts(tokens)
        .iter()
        .any(|part| matches!(part.as_slice(), [TokenTree::Ident(ident)] if ident == word))
}

/// The parts of a list of tokens with `,` between them.
pub(crate) fn parts(tokens: &TokenStream) -> Vec<Vec<TokenTree>> {
    let mut parts = vec![Vec::new()];
    for tree in tokens.clone() {
        match &tree {
            TokenTree::Punct(punct) if punct.as_char() == ',' => parts.push(Vec::new()),
            _ => {
                if let Some(last) = parts.last_mut() {
                    last.push(tree);
                }
            }
        }
    }
    parts.retain(|part| !part.is_empty());
    parts
}

/// True when an attribute `#[derive(…)]` of the list names `name` as the
/// last name of a path.
pub(crate) fn derives(attrs: &[Attribute], name: &str) -> bool {
    attrs
        .iter()
        .filter(|attr| attr_is(attr, &[&["derive"]]))
        .any(|attr| {
            parts(&arguments(attr))
                .iter()
                .any(|part| matches!(part.last(), Some(TokenTree::Ident(ident)) if ident == name))
        })
}

/// The value of a string literal expression.
pub(crate) fn string_of(expr: &Expr) -> Option<(String, u32)> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => Some((text.value(), line_of(text.span()))),
            _ => None,
        },
        Expr::Group(group) => string_of(&group.expr),
        Expr::Paren(paren) => string_of(&paren.expr),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
