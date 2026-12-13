//! The rules of the punctuation of the guard (see the guard).

use proc_macro2::{Punct, Spacing, TokenTree};

use super::frames::{Guard, Kind, Last, Tokens};

/// The operators of two or three characters.
const OPERATORS: [&str; 24] = [
    "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "..", "..=", "...", "+=", "-=", "*=",
    "/=", "%=", "^=", "&=", "|=", "<<", ">>", "<<=", ">>=",
];

/// The operators that open a tail form after an operand.
const TAIL: [&str; 13] = [
    "=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=", ">>=", "->", "@",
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

/// The rules of one punctuation token.
pub(super) fn punct(guard: &mut Guard, first: &Punct) {
    let Some(level) = guard.level() else {
        return;
    };
    if first.as_char() == '\'' {
        // A lifetime or a label: no form. A label after an operand starts
        // a statement.
        level.tokens.next();
        let label = matches!(level.tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Alone);
        if label && guard.after_operand() {
            guard.statement_end();
            guard.set_last(Last::Other);
        }
        return;
    }
    let attribute = level.attribute;
    let operator = operator(first, &mut level.tokens);
    // After a `>` that closed a `<…>`, the `>` can be a shift: the next
    // punctuation counts as a prefix too.
    let prefix = !guard.after_operand() || guard.last() == Last::Closed;
    match operator.as_str() {
        "#" => {
            let last = guard.last();
            guard.set_last(Last::Other);
            if let Some(level) = guard.level() {
                level.attribute = Some(last);
            }
        }
        "!" if attribute.is_some() => {
            if let Some(level) = guard.level() {
                level.attribute = attribute;
            }
        }
        ";" | "=>" => {
            guard.statement_end();
            guard.set_last(Last::Other);
        }
        "," => {
            guard.close_forms();
            guard.set_last(Last::Other);
        }
        "<" | "<<" => {
            let binder = guard.last() == Last::Binder;
            guard.push_frame(if binder { Kind::Binder } else { Kind::Angle });
            if operator == "<<" {
                guard.push_frame(Kind::Angle);
            }
            guard.set_last(Last::Other);
        }
        ">" | ">>" => {
            let mut closed = guard.close_angle();
            if operator == ">>" {
                closed = guard.close_angle().or(closed);
            }
            match closed {
                // `for<'a> fn()`: the type goes on after the binders.
                Some(Kind::Binder) => guard.set_last(Last::Other),
                Some(_) => guard.set_last(Last::Closed),
                None => guard.binary(),
            }
        }
        "|" => guard.pipe(),
        "||" if prefix || guard.top_is_pipe() => {
            guard.pipe();
            guard.pipe();
        }
        "&" | "&&" | "*" | "-" | "!" if prefix => {
            guard.prefix(if operator == "&&" { 2 } else { 1 });
            let amp = operator.starts_with('&');
            guard.set_last(if amp { Last::Amp } else { Last::Other });
        }
        // The `!` of a macro call: the call goes on.
        "!" | "." | "::" | "$" => guard.set_last(Last::Other),
        // `?Sized` in a bound; after an operand, the `?` operator.
        "?" if prefix => guard.set_last(Last::Other),
        "?" => guard.set_last(Last::Operand),
        ".." | "..=" | "..." if prefix => {
            guard.tail();
            guard.set_last(Last::Other);
        }
        _ if TAIL.contains(&operator.as_str()) => {
            if !prefix {
                guard.close_prefix();
            }
            guard.tail();
            guard.set_last(Last::Other);
        }
        _ => guard.binary(),
    }
}
