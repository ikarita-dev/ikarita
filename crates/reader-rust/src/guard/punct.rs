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
/// only `;` and `,` lower it. A joined operator that `syn` can split
/// counts as its parts: `||` (the end of the parameters of a closure and
/// the start of the next, `|a||b|`), `>=` and `>>=` (`let x: V<u8>= v;`),
/// `<<` (`<<A as B>::C as D>`). `<=`, `<<=`, `->`, `=>`, `::`, `..`,
/// `..=`, `...` have no part that `syn` reads as a `<`, a `>` or a `|` of
/// a list: a generic argument cannot start with `=`, and the `>` of `->`
/// and `=>` is never their first character.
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
    let mut next = Last::Prefix;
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
        ";" => guard.reset(),
        "," => guard.comma(),
        "=>" => guard.end_leading_vert(false),
        "=" => {
            guard.end_leading_vert(true);
            guard.add(1);
        }
        ":" | "::" | "$" => {}
        "<" => open_angle(guard),
        "<<" => {
            open_angle(guard);
            open_angle(guard);
        }
        ">" | ">=" => {
            close_angle(guard);
            next = Last::Other;
        }
        ">>" | ">>=" => {
            close_angle(guard);
            close_angle(guard);
            next = Last::Other;
        }
        "|" => pipe(guard, last),
        // `a || b`: one operator of `syn` (`BinOp`), after an operand.
        "||" if binary(guard, last) => guard.add(2),
        // `|a||b|`, `= ||`: two `|`; after `>` or `}`, two `|` that can
        // be anything.
        "||" => {
            let unknown = (last == Last::Other || guard.unsure()) && !guard.in_params();
            pipe(guard, last);
            pipe(guard, if unknown { Last::Other } else { Last::Prefix });
        }
        // `a |= b`, after an operand; else its parts.
        "|=" if binary(guard, last) => guard.add(1),
        "|=" => {
            pipe(guard, last);
            guard.end_leading_vert(true);
            guard.add(1);
        }
        "?" | ".." | "..=" | "..." => {
            guard.add(1);
            next = Last::Other;
        }
        "&&" => guard.add(2),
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
