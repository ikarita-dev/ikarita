//! The rules of the punctuation of the guard (see the guard).

use proc_macro2::{Punct, Spacing, TokenTree};

use super::frames::{Guard, Last, Mark, Tokens};

/// The operators of two or three characters.
const OPERATORS: [&str; 24] = [
    "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "..", "..=", "...", "+=", "-=", "*=",
    "/=", "%=", "^=", "&=", "|=", "<<", ">>", "<<=", ">>=",
];

/// The operator that starts with this punctuation, with the joined
/// punctuation after it.
fn operator(first: &Punct, tokens: &mut Tokens) -> String {
    let mut operator = first.as_char().to_string();
    let mut spacing = first.spacing();
    while spacing == Spacing::Joint {
        let Some(TokenTree::Punct(next)) = tokens.peek() else {
            break;
        };
        let longer = format!("{operator}{}", next.as_char());
        if !OPERATORS.contains(&longer.as_str()) {
            break;
        }
        spacing = next.spacing();
        operator = longer;
        tokens.next();
    }
    operator
}

/// The rules of one punctuation token. Each operator adds to the count;
/// only `;` and `,` lower it.
pub(super) fn punct(guard: &mut Guard, first: &Punct) {
    let last = guard.last();
    let Some(level) = guard.level() else {
        return;
    };
    if first.as_char() == '\'' {
        // A lifetime or a label: its name is read with it.
        level.tokens.next();
        guard.set_last(Last::Other);
        return;
    }
    let operator = operator(first, &mut level.tokens);
    match operator.as_str() {
        "#" => {
            if let Some(level) = guard.level() {
                level.hash = Some(last);
            }
            guard.set_last(Last::Hash);
            return;
        }
        // `#!` of an inner attribute.
        "!" if last == Last::Hash => return,
        // The `!` of a macro call.
        "!" if last == Last::Ident => {}
        ";" => {
            guard.reset();
            guard.set_last(Last::Boundary);
            return;
        }
        "," => guard.comma(),
        ":" | "::" | "$" | "=>" => {}
        "<" => {
            guard.add(1);
            guard.mark(Mark::Angle);
        }
        "<<" => {
            guard.add(1);
            guard.mark(Mark::Angle);
            guard.add(1);
            guard.mark(Mark::Angle);
        }
        ">" | ">>" => {
            // The end of a `<…>`: the count stays, the `<` added its form.
            // With no `<` open, a comparison or a shift: one more form.
            let mut closed = guard.unmark(Mark::Angle);
            if operator == ">>" {
                closed |= guard.unmark(Mark::Angle);
            }
            if !closed {
                guard.add(1);
            }
        }
        "|" => {
            // The start or the end of the parameters of a closure, or an
            // operator: each `|` marks, and no mark of a `|` goes, because
            // the guard cannot know which `|` ends the parameters.
            guard.add(1);
            guard.mark(Mark::Pipe);
        }
        "&&" | "||" => guard.add(2),
        _ => guard.add(1),
    }
    guard.set_last(Last::Other);
}
