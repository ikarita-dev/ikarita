//! The limit of depth of a Rust file before the parse (04b, "A file that
//! the reader does not parse"). `syn` parses and walks by recursion, so a
//! hostile file under 8 MiB can still need more stack than the thread has.
//! The reader reads the tokens first, with a stack of its own, and counts
//! each nesting that can make `syn` recurse. A file over the limit counts
//! as a file with a syntax error.
//!
//! The count is **monotone**: it never goes down on a guess about the
//! grammar. The count at a token is the sum, over the open groups `()`
//! `[]` `{}`, of 1 and the count of the group. In a group, each token that
//! can make `syn` recurse adds to the count: each operator (`&&` and `||`
//! add 2), each `<` and `|` (a `>` that closes a `<` adds nothing), and the
//! words `if`, `match`, `while`, `in`, `let`, `return`, `break`, `yield`,
//! `box`, `become` and `as`. The count of a group ends with it, because
//! the recursion of `syn` inside a group ends at its end. In a group the count goes down only where `syn`
//! is surely back: at `;` to 0, and at `,` to the count after the last `<`
//! or `|` that can still be open (each `<` and each `|` marks; a `>` takes
//! off the mark of a `<`; a `|` keeps its mark, because the guard cannot
//! know which `|` ends the parameters of a closure), or to 0. The count
//! can be too high, never too low. The differential test is the gate: the
//! largest count times 4 is at least the depth of the tree of `syn`.
//!
//! Measured with `syn` 3.0.10 in a debug build on the stack of 1 GiB (the
//! parse, the walk and the visit of the reader): nested generics
//! `Vec<Vec<…>>` overflow from 21 000 levels, `fn()->fn()->…` from
//! 29 000, `impl Fn() -> impl Fn() -> …` from 27 000, `&'a &'a …`,
//! `*const *const …` and `&&…` types from 33 000, nested `{` from 54 000,
//! `match x { _ => match …` from 68 000, `|x| a + |x| a + …` from 48 000;
//! each other measured form later. The limit times 4 is 1.3 times below
//! the lowest of them; the largest count of 42 097 real files is 1 400.

mod frames;
mod punct;

use proc_macro2::{TokenStream, TokenTree};

use frames::{Guard, Last};

/// The most nestings that a token can be inside.
pub(crate) const DEPTH: usize = 4_000;

/// The most tokens of a file, groups included. The largest of 51 000 Rust
/// files of public crates has 1 313 128 (a table of 7 MiB). `syn` needs
/// about 120 bytes for each token; 8 MiB of `?` are 8 million tokens.
pub(crate) const TOKENS: usize = 2_000_000;

/// True when the tokens pass a limit: the file must not go to `syn`.
pub(crate) fn too_deep(stream: TokenStream) -> bool {
    too_deep_tokens(stream.into_iter())
}

/// True when the top-level tokens of a file pass a limit. The guard
/// stops at the first limit, so that the caller can read the rest.
pub(crate) fn too_deep_tokens<'a>(tokens: impl Iterator<Item = TokenTree> + 'a) -> bool {
    measure(tokens, DEPTH).1
}

/// The largest count of the tokens, and true when a limit passed: the
/// count passed `limit`, or the tokens passed `TOKENS`. It stops at the
/// first limit.
pub(crate) fn measure<'a>(
    tokens: impl Iterator<Item = TokenTree> + 'a,
    limit: usize,
) -> (usize, bool) {
    let mut guard = Guard::new(Box::new(tokens));
    let mut most = 0;
    while let Some(level) = guard.levels.last_mut() {
        let Some(token) = level.tokens.next() else {
            guard.end_group();
            continue;
        };
        match token {
            TokenTree::Group(group) => guard.open_group(group),
            TokenTree::Ident(ident) => word(&mut guard, &ident.to_string()),
            TokenTree::Literal(_) => guard.set_last(Last::Other),
            TokenTree::Punct(punct) => punct::punct(&mut guard, &punct),
        }
        most = most.max(guard.depth);
        if guard.depth > limit || guard.count.get() > TOKENS {
            return (most, true);
        }
    }
    (most, false)
}

/// The words that add a form: `syn` can recurse after each of them.
const ADDS: [&str; 11] = [
    "if", "match", "while", "in", "let", "return", "break", "yield", "box", "become", "as",
];

/// The keywords of Rust, strict and reserved: a `!` after them is no macro.
const KEYWORDS: [&str; 52] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

fn word(guard: &mut Guard, word: &str) {
    if ADDS.contains(&word) {
        guard.add(1);
    }
    let last = if KEYWORDS.contains(&word) {
        if word == "fn" { Last::Fn } else { Last::Other }
    } else {
        Last::Ident
    };
    guard.set_last(last);
}

#[cfg(test)]
mod differential;
#[cfg(test)]
pub(crate) mod tests;
