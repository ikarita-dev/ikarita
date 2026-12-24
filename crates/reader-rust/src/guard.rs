//! The limit of depth of a Rust file before the parse (04b, "A file that
//! the reader does not parse"). `syn` parses and walks by recursion, so a
//! hostile file under 8 MiB can still need more stack than the thread has.
//! The reader reads the tokens first, with a stack of its own, and counts
//! each nesting that can make `syn` recurse. A file over the limit counts
//! as a file with a syntax error, with an entry of its own: a file that a
//! limit refuses.
//!
//! The count is **monotone**: it never goes down on a guess about the
//! grammar. The count at a token is the sum, over the open groups `()`
//! `[]` `{}`, of 1 and the count of the group. In a group, each token that
//! can make `syn` recurse adds to the count: each operator (`&&` adds 2),
//! each `<` (a `>` that closes a `<` adds nothing), each `|`, and the words
//! `if`, `match`, `while`, `in`, `let`, `return`, `break`, `yield`, `box`,
//! `become` and `as`. After the word `use`, up to its `;`, each `::`
//! adds 1, also in the `{}` groups of the use tree: `syn` parses a use
//! tree by recursion. The count of a group ends with it, because the
//! recursion of `syn` inside a group ends at its end. In a group the count
//! goes down only where `syn` is surely back: at `;` to 0, at `,` to the
//! count after the last mark that is still open, or to 0, and at the end
//! of an item at an item level (see `items`; the body of a macro call,
//! `m!{}`, ends no item). Each `<`
//! marks, and a `>` takes off its mark. A joined operator applies the
//! rule of each of its characters (see `punct`). A `|` marks as `syn`
//! reads it: the first `|` of the parameters of a closure marks until the
//! `|` that ends them, which adds 1; a `|` after
//! an operand (a binary `|` or a `|` of a pattern) does not mark; a `|`
//! that can be any of them marks until the `;`. The count can be too
//! high, never too low. The differential test is the gate: the largest
//! count times 4 is at least the depth of the tree of `syn`.
//!
//! The limit and the margin of the stack: see `DEPTH`. A chain of calls
//! or indexes (`f()()`, `a[0][0]`) is outside the count (its `.` and `?`
//! count): `syn` parses it in a loop (`trailer_helper`), and the release
//! build holds a chain of 8 MiB.

mod frames;
mod items;
mod punct;

use proc_macro2::{TokenStream, TokenTree};

use frames::{Guard, Last};

/// The most nestings that a token can be inside, in each build. The
/// differential test shows that the tree of `syn` has at most 4 times the
/// count. Measured with `syn` 3.0.10 on the stack of 1 GiB (the parse, the
/// walk of the reader and a visit of the whole tree), the lowest overflow
/// is nested generics: 165 000 levels in the release build, 162 000 in
/// the debug build (the root `Cargo.toml` optimizes `syn`, `proc-macro2`
/// and the reader in it). The limit gives at most 80 000 levels: 2 times
/// below both.
pub(crate) const DEPTH: usize = 20_000;

/// The most tokens of a file, groups included. The largest of 51 000 Rust
/// files of public crates has 1 313 128 (a table of 7 MiB). `syn` needs
/// about 120 bytes for each token; 8 MiB of `?` are 8 million tokens.
pub(crate) const TOKENS: usize = 2_000_000;

/// True when the tokens pass a limit: the file must not go to `syn`.
pub(crate) fn too_deep(stream: TokenStream) -> bool {
    check(stream.into_iter()).passed
}

/// What the guard found in the tokens of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Checked {
    /// True when the tokens pass a limit: the file must not go to `syn`.
    pub passed: bool,
    /// The tokens read, groups included: all tokens of a file that passes
    /// no limit.
    pub tokens: usize,
}

/// Checks the top-level tokens of a file. The guard stops at the first
/// limit, so that the caller can read the rest.
pub(crate) fn check<'a>(tokens: impl Iterator<Item = TokenTree> + 'a) -> Checked {
    let (_, passed, tokens) = measure_all(tokens, DEPTH);
    Checked { passed, tokens }
}

/// The largest count of the tokens, and true when a limit passed: the
/// count passed `limit`, or the tokens passed `TOKENS`. It stops at the
/// first limit.
#[cfg(test)]
pub(crate) fn measure<'a>(
    tokens: impl Iterator<Item = TokenTree> + 'a,
    limit: usize,
) -> (usize, bool) {
    let (most, passed, _) = measure_all(tokens, limit);
    (most, passed)
}

/// `measure`, with the number of tokens read.
fn measure_all<'a>(
    tokens: impl Iterator<Item = TokenTree> + 'a,
    limit: usize,
) -> (usize, bool, usize) {
    let mut guard = Guard::new(Box::new(tokens));
    let mut most = 0;
    while let Some(level) = guard.levels.last_mut() {
        let Some(token) = level.tokens.next() else {
            guard.end_group();
            continue;
        };
        let tree_next = guard.take_tree_next();
        let bang_next = guard.take_bang_next();
        match token {
            TokenTree::Group(group) => guard.open_group(group, tree_next, bang_next),
            TokenTree::Ident(ident) => word(&mut guard, &ident.to_string()),
            TokenTree::Literal(_) => guard.set_last(Last::Operand),
            TokenTree::Punct(punct) => punct::punct(&mut guard, &punct),
        }
        most = most.max(guard.depth);
        if guard.depth > limit || guard.count.get() > TOKENS {
            return (most, true, guard.count.get());
        }
    }
    (most, false, guard.count.get())
}

/// The words that add a form: `syn` can recurse after each of them.
fn adds(word: &str) -> bool {
    matches!(
        word,
        "if" | "match"
            | "while"
            | "in"
            | "let"
            | "return"
            | "break"
            | "yield"
            | "box"
            | "become"
            | "as"
    )
}

/// The keywords of Rust, strict and reserved: a `!` after them is no macro.
fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
            | "try"
            | "gen"
    )
}

/// The keywords that are an operand.
fn is_operand(word: &str) -> bool {
    matches!(
        word,
        "self" | "Self" | "super" | "crate" | "true" | "false" | "await"
    )
}

/// The words after which an operand starts, with the words of `adds`:
/// `move |x| x`, `async |x| x`.
fn is_prefix(word: &str) -> bool {
    matches!(word, "move" | "async")
}

fn word(guard: &mut Guard, word: &str) {
    if adds(word) {
        guard.add(1);
    }
    if word == "use" {
        guard.start_use();
    }
    guard.item_word(word);
    if word == "if" || word == "in" {
        // A match guard or the `in` of `for`: no closure parameter.
        guard.end_leading_vert(false);
    }
    let last = if !is_keyword(word) {
        Last::Ident
    } else if is_operand(word) {
        Last::Operand
    } else if adds(word) || is_prefix(word) {
        Last::Prefix
    } else {
        Last::Other
    };
    guard.set_last(last);
}

#[cfg(test)]
mod differential;
#[cfg(test)]
mod item_tests;
#[cfg(test)]
mod probes;
#[cfg(test)]
pub(crate) mod tests;
