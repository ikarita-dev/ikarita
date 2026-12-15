//! The attributes that the reader reads (04a, 04b): a `cfg` condition
//! that needs `test`, a test item, the `path` of a module, and the doc
//! attributes of a description.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::{AttrStyle, Attribute, Expr, ImplItem, Item, Lit, Meta, TraitItem};

/// One doc attribute whose value is a string literal (04b).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DocValue {
    pub text: String,
    /// True for a block comment (`/** */`, `/*! */`).
    pub block: bool,
    pub first_line: u32,
    pub last_line: u32,
}

/// True when the attribute is `#[cfg(...)]` with a condition that needs
/// `test`: a test module (04b).
pub(crate) fn is_cfg_test(attr: &Attribute) -> bool {
    match &attr.meta {
        Meta::List(list) if list.path.is_ident("cfg") => needs_test(list.tokens.clone()),
        _ => false,
    }
}

/// True for a test item (04a): an attribute `cfg` that needs `test`, or
/// an attribute whose path ends with the segment `test`.
pub(crate) fn is_test_item(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        is_cfg_test(attr)
            || attr
                .path()
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "test")
    })
}

/// True when a `cfg` condition needs `test` (04b): `test` does; `all(…)`
/// when one of its parts does; `any(…)` when each of its parts does;
/// `not(…)` and each other form do not.
pub(crate) fn needs_test(tokens: TokenStream) -> bool {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    condition_needs_test(&trees)
}

fn condition_needs_test(trees: &[TokenTree]) -> bool {
    match trees {
        [TokenTree::Ident(ident)] => ident == "test",
        [TokenTree::Ident(ident), TokenTree::Group(group)]
            if group.delimiter() == Delimiter::Parenthesis =>
        {
            let parts = split_commas(group.stream());
            if ident == "all" {
                parts.iter().any(|part| condition_needs_test(part))
            } else if ident == "any" {
                parts.iter().all(|part| condition_needs_test(part))
            } else {
                false
            }
        }
        _ => false,
    }
}

/// The parts of a list with `,` between them, without an empty last part.
fn split_commas(stream: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut parts = vec![Vec::new()];
    for tree in stream {
        match &tree {
            TokenTree::Punct(punct) if punct.as_char() == ',' => parts.push(Vec::new()),
            _ => {
                if let Some(last) = parts.last_mut() {
                    last.push(tree);
                }
            }
        }
    }
    if parts.last().is_some_and(Vec::is_empty) {
        parts.pop();
    }
    parts
}

/// The value of the first `#[path = "…"]` attribute (04b).
pub(crate) fn path_value(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().find_map(|attr| match &attr.meta {
        Meta::NameValue(pair) if pair.path.is_ident("path") => string_literal(&pair.value),
        _ => None,
    })
}

/// The doc attributes of one style whose value is a string literal, in
/// source order (04b). A value that is a macro call does not count.
pub(crate) fn doc_values(attrs: &[Attribute], inner: bool) -> Vec<DocValue> {
    attrs
        .iter()
        .filter(|attr| matches!(attr.style, AttrStyle::Inner(_)) == inner)
        .filter_map(|attr| match &attr.meta {
            Meta::NameValue(pair) if pair.path.is_ident("doc") => {
                let text = string_literal(&pair.value)?;
                let span = attr.pound_token.span;
                let block = span
                    .source_text()
                    .is_some_and(|source| source.starts_with("/**") || source.starts_with("/*!"));
                Some(DocValue {
                    text,
                    block,
                    first_line: line(span.start().line),
                    last_line: line(attr.bracket_token.span.close().end().line),
                })
            }
            _ => None,
        })
        .collect()
}

fn string_literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => Some(text.value()),
            _ => None,
        },
        _ => None,
    }
}

/// A line of `proc-macro2` as a line of the model.
pub(crate) fn line(line: usize) -> u32 {
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// The attributes of an item, for the test of a test item.
pub(crate) fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        Item::ExternCrate(item) => &item.attrs,
        Item::Fn(item) => &item.attrs,
        Item::ForeignMod(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Mod(item) => &item.attrs,
        Item::Static(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        Item::Trait(item) => &item.attrs,
        Item::TraitAlias(item) => &item.attrs,
        Item::Type(item) => &item.attrs,
        Item::Union(item) => &item.attrs,
        Item::Use(item) => &item.attrs,
        _ => &[],
    }
}

pub(crate) fn impl_item_attrs(item: &ImplItem) -> &[Attribute] {
    match item {
        ImplItem::Const(item) => &item.attrs,
        ImplItem::Fn(item) => &item.attrs,
        ImplItem::Type(item) => &item.attrs,
        ImplItem::Macro(item) => &item.attrs,
        _ => &[],
    }
}

pub(crate) fn trait_item_attrs(item: &TraitItem) -> &[Attribute] {
    match item {
        TraitItem::Const(item) => &item.attrs,
        TraitItem::Fn(item) => &item.attrs,
        TraitItem::Type(item) => &item.attrs,
        TraitItem::Macro(item) => &item.attrs,
        _ => &[],
    }
}

#[cfg(test)]
mod tests;
