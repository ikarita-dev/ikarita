//! The limits of a Rust file before the parse (04b, "A file that the
//! reader does not parse"). `syn` parses and walks by recursion, so a
//! hostile file under 8 MiB can still need more stack than the thread has.
//! The reader reads the tokens first, with a stack of its own, and
//! measures the forms that make a deep recursion. A file over a limit
//! counts as a file with a syntax error.
//!
//! Measured with `syn` 3.0.10 in a debug build on the stack of 1 GiB (the
//! parse, a visit and the drop): nested `{`, `(` or `[` overflow from
//! about 50 000 levels, nested `mod a {` from 28 000, nested generics
//! `Vec<Vec<…>>` from 20 000, a run of `&` from 32 000, nested closures
//! `|x| |x| …` from 67 000, `return return …` from 110 000, a chain of
//! `a = a = …` from 130 000, a run of `!` or `-` from 260 000. A chain of
//! a binary operator, of method calls, of fields or of `else if` does not
//! overflow under 8 MiB. Each limit is at least 5 times below the
//! measured overflow, and far above real code.

use proc_macro2::{Spacing, TokenStream, TokenTree};

/// The most groups and generic brackets around a token.
pub(crate) const DEPTH: usize = 4_000;

/// The longest run of prefix operators and keywords (`! - * &`, `mut`,
/// `return`, `break`, `yield`, `move`, `box`).
pub(crate) const RUN: usize = 1_000;

/// The most `|` or `=` in one expression: the tokens of one group between
/// `;` or `,`.
pub(crate) const SEGMENT: usize = 5_000;

/// The keywords that start an expression inside an expression.
const PREFIX_WORDS: [&str; 6] = ["mut", "return", "break", "yield", "move", "box"];

/// The counts of one group.
#[derive(Default)]
struct Level {
    angles: usize,
    pipes: usize,
    assigns: usize,
}

/// True when the tokens pass a limit: the file must not go to `syn`.
pub(crate) fn too_deep(stream: TokenStream) -> bool {
    let mut stack = vec![(stream.into_iter().peekable(), Level::default())];
    let mut angles = 0usize;
    let mut run = 0usize;
    let mut previous: Option<(char, Spacing)> = None;
    while let Some((tokens, level)) = stack.last_mut() {
        let level: &mut Level = level;
        let Some(token) = tokens.next() else {
            if let Some((_, done)) = stack.pop() {
                angles -= done.angles;
            }
            run = 0;
            previous = None;
            continue;
        };
        let mut punct = None;
        match &token {
            TokenTree::Group(group) => {
                run = 0;
                previous = None;
                stack.push((group.stream().into_iter().peekable(), Level::default()));
                if stack.len() + angles > DEPTH {
                    return true;
                }
                continue;
            }
            TokenTree::Ident(ident) => {
                let word = ident.to_string();
                run = if PREFIX_WORDS.contains(&word.as_str()) {
                    run + 1
                } else {
                    0
                };
            }
            TokenTree::Literal(_) => run = 0,
            TokenTree::Punct(token) => {
                let sign = token.as_char();
                let joined_before = previous.is_some_and(|(_, spacing)| spacing == Spacing::Joint);
                let before = previous.filter(|_| joined_before).map(|(sign, _)| sign);
                let after = match (token.spacing(), tokens.peek()) {
                    (Spacing::Joint, Some(TokenTree::Punct(next))) => Some(next.as_char()),
                    _ => None,
                };
                run = if matches!(sign, '!' | '-' | '*' | '&') {
                    run + 1
                } else {
                    0
                };
                match sign {
                    ';' => {
                        angles -= level.angles;
                        *level = Level::default();
                    }
                    ',' => {
                        level.pipes = 0;
                        level.assigns = 0;
                    }
                    '<' if !matches!(after, Some('=' | '<')) && before != Some('<') => {
                        level.angles += 1;
                        angles += 1;
                    }
                    '>' if !matches!(before, Some('-' | '=' | '>')) && after != Some('=') => {
                        if level.angles > 0 {
                            level.angles -= 1;
                            angles -= 1;
                        }
                    }
                    '>' if before == Some('>') && level.angles > 0 => {
                        level.angles -= 1;
                        angles -= 1;
                    }
                    '|' => level.pipes += 1,
                    '=' if !matches!(before, Some('=' | '!' | '<' | '>'))
                        && !matches!(after, Some('=' | '>')) =>
                    {
                        level.assigns += 1;
                    }
                    _ => {}
                }
                if stack.len() + angles > DEPTH || level_over(stack.last().map(|(_, level)| level))
                {
                    return true;
                }
                punct = Some((sign, token.spacing()));
            }
        }
        if run > RUN {
            return true;
        }
        previous = punct;
    }
    false
}

fn level_over(level: Option<&Level>) -> bool {
    level.is_some_and(|level| level.pipes > SEGMENT || level.assigns > SEGMENT)
}

#[cfg(test)]
mod tests;
