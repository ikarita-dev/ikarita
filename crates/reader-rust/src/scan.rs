//! The token scan of a file with a syntax error (04b, "A file with a
//! syntax error"): the `mod` items at the top level and inside the braces
//! of a top-level `mod name { … }`, with the attributes directly before
//! them.

use std::collections::VecDeque;
use std::str::FromStr;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::Attribute;
use syn::parse::Parser;

use crate::attrs::line;
use crate::guard;
use crate::source::{Body, ItemAttrs, ModItem, unraw};

/// The `mod` items of the text, or `None` when it is not a token stream
/// (for example a bracket that is not closed).
pub(crate) fn mod_items(text: &str) -> Option<Vec<ModItem>> {
    let stream = TokenStream::from_str(text).ok()?;
    Some(scan(stream.into_iter(), true))
}

/// The `mod` items of the tokens of a file.
pub(crate) fn mod_items_of(tokens: impl Iterator<Item = TokenTree>) -> Vec<ModItem> {
    scan(tokens, true)
}

/// The attributes and the visibility that are before a `mod` item.
#[derive(Default)]
struct Before {
    attrs: Vec<TokenTree>,
    first_line: Option<u32>,
}

/// The tokens of a stream with a window of the next three: the scan
/// never holds a copy of all the tokens of a large file.
struct Window<I> {
    tokens: I,
    ahead: VecDeque<TokenTree>,
}

impl<I: Iterator<Item = TokenTree>> Window<I> {
    /// The next tokens, at most three.
    fn next_three(&mut self) -> &[TokenTree] {
        while self.ahead.len() < 3 {
            let Some(token) = self.tokens.next() else {
                break;
            };
            self.ahead.push_back(token);
        }
        self.ahead.make_contiguous()
    }

    fn advance(&mut self, count: usize) {
        self.ahead.drain(..count.min(self.ahead.len()));
    }
}

fn scan(tokens: impl Iterator<Item = TokenTree>, top: bool) -> Vec<ModItem> {
    let mut window = Window {
        tokens,
        ahead: VecDeque::new(),
    };
    let mut items = Vec::new();
    let mut before = Before::default();
    loop {
        let trees = window.next_three();
        let Some(tree) = trees.first() else {
            break;
        };
        let mut used = 1;
        match tree {
            TokenTree::Punct(punct) if punct.as_char() == '#' => {
                if let Some(TokenTree::Group(group)) = trees.get(1)
                    && group.delimiter() == Delimiter::Bracket
                {
                    before
                        .first_line
                        .get_or_insert(line(punct.span().start().line));
                    before
                        .attrs
                        .extend([tree.clone(), TokenTree::Group(group.clone())]);
                    window.advance(2);
                    continue;
                }
                before = Before::default();
            }
            TokenTree::Ident(ident) if ident == "pub" => {
                before
                    .first_line
                    .get_or_insert(line(ident.span().start().line));
                if let Some(TokenTree::Group(group)) = trees.get(1)
                    && group.delimiter() == Delimiter::Parenthesis
                {
                    used = 2;
                }
            }
            TokenTree::Ident(ident) if ident == "mod" => {
                if let Some((item, count)) = mod_item(trees, &before, top) {
                    items.push(item);
                    window.advance(count);
                    before = Before::default();
                    continue;
                }
                before = Before::default();
            }
            _ => before = Before::default(),
        }
        window.advance(used);
    }
    items
}

/// The item that starts at the word `mod`, and the number of trees that
/// it uses: `mod <identifier> ;` or `mod <identifier> { … }`.
fn mod_item(trees: &[TokenTree], before: &Before, top: bool) -> Option<(ModItem, usize)> {
    let [TokenTree::Ident(word), TokenTree::Ident(name), end, ..] = trees else {
        return None;
    };
    let body = match end {
        TokenTree::Punct(punct) if punct.as_char() == ';' => None,
        TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
            Some(std::rc::Rc::new(Body {
                items: if top {
                    scan(group.stream().into_iter(), false)
                } else {
                    Vec::new()
                },
                last_line: line(group.span_close().end().line),
                code: std::rc::Rc::default(),
            }))
        }
        _ => return None,
    };
    let mod_line = line(word.span().start().line);
    let item = ModItem {
        attrs: ItemAttrs::of(&attributes(&before.attrs)),
        outer_docs: Vec::new(),
        inner_docs: Vec::new(),
        name: unraw(&name.to_string()),
        mod_line,
        first_line: before.first_line.unwrap_or(mod_line),
        body,
    };
    Some((item, 3))
}

/// The attributes of the tokens `#[…]`, read by the normal rules. Tokens
/// that pass a limit of the guard give no attribute, so that `syn` never
/// parses them.
fn attributes(trees: &[TokenTree]) -> Vec<Attribute> {
    let stream: TokenStream = trees.iter().cloned().collect();
    if guard::too_deep(stream.clone()) {
        return Vec::new();
    }
    Attribute::parse_outer.parse2(stream).unwrap_or_default()
}

#[cfg(test)]
mod tests;
