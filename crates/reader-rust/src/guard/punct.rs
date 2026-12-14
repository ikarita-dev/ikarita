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
/// only `;` and `,` lower it. A joined operator applies the rule of each
/// of its characters, in order, because `syn` reads a single character of
/// it where its grammar needs one (`|a||b|`, `let x: V<u8>= v;`). The only
/// joined tokens with a rule of their own are those that `syn` always
/// reads whole, cited below.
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
        // `->`: `syn` reads `Token![->]` (`ReturnType::parse`); no generic
        // list ends with its `>`, which is never a first character.
        "->" => {
            guard.add(1);
            guard.set_last(Last::Prefix);
        }
        // `=>`: `syn` reads `Token![=>]` (`Arm::parse`, after the pattern
        // and its guard): the end of a pattern, no `=` and no `>`.
        "=>" => {
            guard.end_leading_vert(false);
            guard.equals();
            guard.set_last(Last::Prefix);
        }
        // `a || b` and `a |= b` after an operand: `syn` reads `Token![||]`
        // and `Token![|=]` before `Token![|]` (`BinOp::parse`), as one
        // binary operator.
        "||" | "|=" if binary(guard, last) => {
            guard.add(2);
            if operator == "|=" {
                guard.equals();
            }
            guard.set_last(Last::Prefix);
        }
        // `::` inside a `use` item, up to its `;`: `syn` parses a use tree
        // by recursion (`UseTree::parse`), one level for each `::`, also
        // inside the `{}` groups of the item. Elsewhere `::` adds nothing:
        // `syn` reads the segments of a path in a loop.
        "::" => {
            guard.path_separator();
            guard.set_last(Last::Prefix);
        }
        _ => operator
            .chars()
            .for_each(|character| single(guard, character)),
    }
}

/// The rule of one character of punctuation.
fn single(guard: &mut Guard, character: char) {
    let last = guard.last();
    let mut next = Last::Prefix;
    // The mark of a `!` holds only up to the next character (`!=`).
    if let Some(level) = guard.level() {
        level.bang_next = false;
    }
    match character {
        '#' => {
            if let Some(level) = guard.level() {
                level.hash = Some(last);
            }
            next = Last::Hash;
        }
        // `#!` of an inner attribute; the `!` of a macro call; or the
        // never type or a `!` of an expression, which adds 1. A `{}` group
        // right after it can be the body of a macro (see `items`).
        '!' => {
            if last == Last::Hash {
                next = Last::Hash;
            } else if last != Last::Ident {
                guard.add(1);
            }
            guard.bang(last == Last::Prefix);
        }
        ';' => guard.reset(),
        ',' => guard.comma(),
        // The end of a pattern: `let | A = x`. After its `>` (`V<u8>=`),
        // a `=` can start an expression of an item.
        '=' => {
            guard.end_leading_vert(true);
            guard.equals();
            guard.add(1);
        }
        ':' | '$' => {}
        '<' => open_angle(guard),
        '>' => {
            close_angle(guard);
            next = Last::Other;
        }
        '|' => pipe(guard, last),
        // `?`, and the `.` of `..`: an operand can follow or not.
        '?' | '.' => {
            guard.add(1);
            next = Last::Other;
        }
        _ => guard.add(1),
    }
    guard.set_last(next);
}

fn last_is_operand(last: Last) -> bool {
    matches!(last, Last::Ident | Last::Operand)
}

/// True when a `|` here is surely a binary `|` or a `|` of a pattern: it
/// follows an operand, and no parameters of a closure can be open.
fn binary(guard: &Guard, last: Last) -> bool {
    last_is_operand(last) && !guard.in_params() && !guard.unsure()
}

/// A `<`: one form, and a mark for the `,` of a generic list.
fn open_angle(guard: &mut Guard) {
    guard.add(1);
    guard.mark(Mark::Angle);
}

/// A `>`: the end of the last `<…>`, whose `<` added its form; with no
/// `<` open, a comparison or a shift: one more form.
fn close_angle(guard: &mut Guard) {
    if !guard.unmark(Mark::Angle) {
        guard.add(1);
    }
}

/// One `|`. In the parameters of a closure, it ends them. After an
/// operand, it is a binary `|` or a `|` of a pattern: `syn` reads both in
/// a loop (`parse_expr` and `multi_pat_impl`), so the `,` after it ends
/// them: one form, no mark. At the start of a group or after a token
/// that an operand follows, it opens the parameters of a closure (or is
/// the leading `|` of a pattern). After any other token (`>`, `}`, a
/// label, `?`, `..`), it can be any of them: one form, and a mark that
/// stays; up to the `;`, each `|` is then a `|` that can be anything.
fn pipe(guard: &mut Guard, last: Last) {
    if guard.in_params() {
        guard.close_params();
    } else if binary(guard, last) {
        guard.add(1);
    } else if matches!(last, Last::Start | Last::Prefix) && !guard.unsure() {
        guard.open_params();
    } else {
        guard.unsure_pipe();
    }
    guard.set_last(Last::Prefix);
}
