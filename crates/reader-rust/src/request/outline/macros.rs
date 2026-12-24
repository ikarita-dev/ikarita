//! The macros of the outline (33d, "How a call is followed"): what a
//! `macro_rules!` item holds, and the calls inside a macro call whose
//! tokens are no Rust expressions.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::{ItemMacro, Lit};

use super::{MacroItem, Names, TextPart};
use crate::patterns::line_of;
use crate::source::unraw;
use ikarita_model::sql::is_sql;

/// The macros whose texts a person reads: no text in them is SQL.
const MESSAGES: [&str; 25] = [
    "info",
    "warn",
    "error",
    "debug",
    "trace",
    "log",
    "event",
    "span",
    "println",
    "eprintln",
    "print",
    "eprint",
    "panic",
    "bail",
    "anyhow",
    "ensure",
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "unreachable",
    "todo",
    "unimplemented",
    "dbg",
    "miette",
];

/// True for a macro whose texts are messages.
pub(super) fn is_message(name: &str) -> bool {
    MESSAGES.contains(&name)
}

/// True when the tokens can hold a call.
pub(super) fn has_group(tokens: &TokenStream) -> bool {
    let mut tokens = tokens.clone().into_iter();
    tokens.any(|token| matches!(token, TokenTree::Group(_)))
}

/// The SQL texts and the calls of a `macro_rules!` item.
pub(super) fn macro_item(item: &ItemMacro, module: &Names) -> Option<MacroItem> {
    let name = item.ident.as_ref()?;
    let mut made = MacroItem {
        module: module.clone(),
        name: name.to_string(),
        texts: Vec::new(),
        calls: calls_of(&item.mac.tokens),
    };
    texts_of(&item.mac.tokens, &mut made.texts);
    Some(made)
}

fn texts_of(tokens: &TokenStream, texts: &mut Vec<(Vec<TextPart>, u32)>) {
    for token in tokens.clone() {
        match token {
            TokenTree::Group(group) => texts_of(&group.stream(), texts),
            TokenTree::Literal(literal) => {
                let line = line_of(literal.span());
                if let Lit::Str(text) = Lit::new(literal)
                    && is_sql(&text.value())
                {
                    texts.push((vec![TextPart::Fixed(text.value())], line));
                }
            }
            _ => {}
        }
    }
}

/// Each `a::b(` and `a(` of the tokens that is not a method.
pub(super) fn calls_of(tokens: &TokenStream) -> Vec<Names> {
    let mut calls = Vec::new();
    collect(tokens, &mut calls);
    calls
}

fn collect(tokens: &TokenStream, calls: &mut Vec<Names>) {
    let mut names: Names = Vec::new();
    // How many `:` stand after the last name.
    let mut colons = 0;
    let mut after_dot = false;
    for token in tokens.clone() {
        match token {
            TokenTree::Ident(ident) => {
                if colons != 2 {
                    names.clear();
                }
                if !after_dot {
                    names.push(unraw(&ident));
                }
                colons = 0;
                after_dot = false;
            }
            TokenTree::Punct(punct) => {
                match punct.as_char() {
                    ':' if !names.is_empty() => colons += 1,
                    // `$crate::a(`.
                    '$' => {}
                    other => {
                        names.clear();
                        colons = 0;
                        after_dot = other == '.';
                    }
                };
            }
            TokenTree::Group(group) => {
                if group.delimiter() == Delimiter::Parenthesis && !names.is_empty() && colons == 0 {
                    calls.push(std::mem::take(&mut names));
                }
                names.clear();
                colons = 0;
                after_dot = false;
                collect(&group.stream(), calls);
            }
            TokenTree::Literal(_) => names.clear(),
        }
    }
}
