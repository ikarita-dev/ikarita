//! The parse of one Rust file (04b): the guard, `syn`, the `mod` items,
//! the code of each scope with the budget of paths of the file (04c), or
//! the token scan of a file with a syntax error.

use std::rc::Rc;
use std::str::FromStr;

use proc_macro2::{TokenStream, TokenTree};
use syn::{Item, ItemMod, Visibility};

use super::{Body, ItemAttrs, ModItem, SourceFile, unraw};
use crate::attrs::{doc_values, line};
use crate::code::{PathBudget, ScopeCode, scope_code};
use crate::{guard, scan};

/// The largest Rust file that the reader parses: a larger file counts as
/// a file that a limit refuses, with no token scan (04b).
pub(crate) const LIMIT: usize = 8 << 20;

/// One parsed file: its facts, its syntax tree when `syn` parsed it, and
/// the tokens that the guard read (the work of the parse child, 03e).
pub(crate) struct Parsed {
    pub file: SourceFile,
    pub syntax: Option<syn::File>,
    pub tokens: usize,
}

/// A file with a syntax error and no module.
fn broken(tokens: usize) -> Parsed {
    let file = SourceFile {
        syntax_error: true,
        ..SourceFile::default()
    };
    Parsed {
        file,
        syntax: None,
        tokens,
    }
}

/// A file that a limit refused, with no module.
pub(crate) fn refused() -> SourceFile {
    SourceFile {
        syntax_error: true,
        refused: true,
        ..SourceFile::default()
    }
}

/// Parses the bytes of one Rust file, and gives its syntax tree too.
#[cfg(test)]
pub(crate) fn parse_full(bytes: &[u8]) -> (SourceFile, Option<syn::File>) {
    let parsed = parse_counted(bytes);
    (parsed.file, parsed.syntax)
}

/// Parses the bytes of one Rust file, with the count of its tokens.
pub(crate) fn parse_counted(bytes: &[u8]) -> Parsed {
    if bytes.len() > LIMIT {
        return Parsed {
            file: refused(),
            syntax: None,
            tokens: 0,
        };
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return broken(0);
    };
    // A file that is not a token stream, or that passes a limit of the
    // guard, does not go to `syn` (04b).
    let Ok(tokens) = TokenStream::from_str(text) else {
        return broken(0);
    };
    // The guard reads the tokens one time. The top-level tokens that it
    // read (at most `guard::TOKENS`) are kept for the token scan, with the
    // tokens after them: no copy of the whole token list.
    let mut rest = tokens.into_iter();
    let mut read: Vec<TokenTree> = Vec::new();
    let checked = guard::check(rest.by_ref().inspect(|token| read.push(token.clone())));
    if checked.passed {
        let file = SourceFile {
            items: scan::mod_items_of(read.into_iter().chain(rest)),
            ..refused()
        };
        return Parsed {
            file,
            syntax: None,
            tokens: checked.tokens,
        };
    }
    // `syn` makes its own tokens: these are not kept during the parse.
    drop((read, rest));
    let Some(syntax) = syn::parse_file(text).ok() else {
        let mut parsed = broken(checked.tokens);
        parsed.file.items = scan::mod_items(text).unwrap_or_default();
        return parsed;
    };
    let budget = PathBudget::new();
    // The modules written inside the file first, then the code around
    // them: the order of the budget of paths (04c).
    let items = items_of(&syntax.items, false, &budget);
    let code = Rc::new(scope_code(&syntax.items, true, &budget));
    let file = SourceFile {
        syntax_error: false,
        refused: false,
        over_paths: budget.is_spent(),
        inner_docs: doc_values(&syntax.attrs, true),
        items,
        code,
    };
    Parsed {
        file,
        syntax: Some(syntax),
        tokens: checked.tokens,
    }
}

/// The `mod` items of a list of items. The items inside a function, an
/// `impl`, a trait or a macro call are not visited (04b). `test` is true
/// inside a test item: the code of its modules is never used, so it is
/// not collected.
fn items_of(items: &[Item], test: bool, budget: &PathBudget) -> Vec<ModItem> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(item) => Some(mod_item(item, test, budget)),
            _ => None,
        })
        .collect()
}

fn mod_item(item: &ItemMod, test: bool, budget: &PathBudget) -> ModItem {
    let attrs = ItemAttrs::of(&item.attrs);
    let test = test || attrs.test_item;
    let mod_line = line(item.mod_token.span.start().line);
    let item_line = match &item.vis {
        Visibility::Public(token) => line(token.span.start().line),
        Visibility::Restricted(restricted) => line(restricted.pub_token.span.start().line),
        Visibility::Inherited => mod_line,
    };
    let first_line = item
        .attrs
        .iter()
        .find(|attr| matches!(attr.style, syn::AttrStyle::Outer))
        .map_or(item_line, |attr| line(attr.pound_token.span.start().line));
    let body = item.content.as_ref().map(|(brace, items)| {
        let inside = items_of(items, test, budget);
        let code = if test {
            ScopeCode::default()
        } else {
            scope_code(items, false, budget)
        };
        Rc::new(Body {
            items: inside,
            last_line: line(brace.span.close().end().line),
            code: Rc::new(code),
        })
    });
    ModItem {
        attrs,
        outer_docs: doc_values(&item.attrs, false),
        inner_docs: doc_values(&item.attrs, true),
        name: unraw(&item.ident.to_string()),
        mod_line,
        first_line,
        body,
    }
}
