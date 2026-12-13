//! The limit of depth of a Rust file before the parse (04b, "A file that
//! the reader does not parse"). `syn` parses and walks by recursion, so a
//! hostile file under 8 MiB can still need more stack than the thread has.
//! The reader reads the tokens first, with a stack of its own, and counts
//! each nesting that can make `syn` recurse. A file over the limit counts
//! as a file with a syntax error.
//!
//! The count at a token is the sum, over the open frames, of 1 for the
//! frame and of its open forms. A frame is a group `()` `[]` `{}`, a
//! generic bracket `<…>`, or the parameters `|…|` of a closure. A form
//! is open from its token to the end of the expression, type or pattern
//! that holds it:
//!
//! - a **prefix** form (`!`, `-`, `*`, `&`, `if`, `match`, `let`, `dyn`,
//!   …) closes at the next binary operator after an operand;
//! - a **tail** form (`return`, `break`, `yield`, `in`, a closure, a
//!   prefix `..`, `=`, `+=`, `->`, `@`) holds the rest of its frame, and
//!   takes in the prefix forms before it.
//!
//! `;`, `=>`, and a word after an operand that cannot go on with it (the
//! next item or statement) close each form and each bracket of the group;
//! `,` closes the forms of its frame. A count is never lowered while
//! `syn` can still be inside the form: the count can be too high, never
//! too low.
//!
//! Measured with `syn` 3.0.10 in a debug build on the stack of 1 GiB (the
//! parse, the walk and the visit of the reader): nested generics
//! `Vec<Vec<…>>` overflow from 21 000 levels, `fn()->fn()->…` from
//! 29 000, `impl Fn() -> impl Fn() -> …` from 27 000, `&'a &'a …`,
//! `*const *const …` and `&&…` types from 33 000, nested `{` from 54 000,
//! `match x { _ => match …` from 68 000, `|x| a + |x| a + …` from 48 000;
//! each other measured form later. The limit is 5 times below the lowest
//! of them, and far above real code.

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
    let mut guard = Guard::new(Box::new(tokens));
    let mut count = 0usize;
    while let Some(level) = guard.levels.last_mut() {
        let Some(token) = level.tokens.next() else {
            guard.end_group();
            continue;
        };
        count += 1;
        if count > TOKENS {
            return true;
        }
        match token {
            TokenTree::Group(group) => guard.open_group(group),
            TokenTree::Ident(ident) => word(&mut guard, &ident.to_string()),
            TokenTree::Literal(_) => {
                if guard.after_operand() {
                    guard.statement_end();
                }
                guard.set_last(Last::Literal);
            }
            TokenTree::Punct(punct) => punct::punct(&mut guard, &punct),
        }
        if guard.depth > DEPTH {
            return true;
        }
    }
    false
}

/// The words that go on after an operand: `x as T`, `if a {} else {}`,
/// `for x in y`, `&raw const x`.
const GO_ON: [&str; 5] = ["as", "else", "in", "const", "mut"];

/// The words that open a tail form.
const TAIL: [&str; 6] = ["return", "break", "yield", "box", "in", "become"];

/// The words that open a prefix form.
const PREFIX: [&str; 12] = [
    "if", "match", "while", "for", "loop", "unsafe", "async", "let", "ref", "dyn", "impl", "try",
];

/// The words that are an operand.
const OPERAND: [&str; 9] = [
    "self", "Self", "super", "crate", "true", "false", "await", "continue", "_",
];

/// The other keywords of Rust: they open nothing and are no operand.
/// The contextual words (`union`, `raw`, `default`, …) are operands,
/// except `raw` after `&`.
const NEUTRAL: [&str; 26] = [
    "as", "const", "else", "enum", "extern", "fn", "mod", "move", "mut", "pub", "static", "struct",
    "trait", "type", "use", "where", "abstract", "do", "final", "macro", "override", "priv",
    "typeof", "unsized", "virtual", "gen",
];

fn word(guard: &mut Guard, word: &str) {
    let last = guard.last();
    // `&raw const x`: `raw` here is no operand.
    if word == "raw" && last == Last::Amp {
        guard.set_last(Last::Other);
        return;
    }
    if guard.after_operand() && last != Last::Literal && !GO_ON.contains(&word) {
        guard.statement_end();
    }
    if TAIL.contains(&word) {
        guard.tail();
        guard.set_last(Last::Other);
    } else if PREFIX.contains(&word) {
        // `else if` is a chain, not a nesting that grows the stack much.
        if !(word == "if" && last == Last::Else) {
            guard.prefix(1);
        }
        guard.set_last(Last::Other);
    } else if word == "else" {
        guard.set_last(Last::Else);
    } else if OPERAND.contains(&word) || !NEUTRAL.contains(&word) {
        guard.set_last(Last::Operand);
    } else {
        guard.set_last(Last::Other);
    }
}

#[cfg(test)]
pub(crate) mod tests;
