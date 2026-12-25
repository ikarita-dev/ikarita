//! The fixed texts of the code (33d, "The tables"): a string, `concat!`,
//! `format!` and a sum of strings, with a hole for each part that the
//! reader does not know, and with the names of the constants in it.

use serde::{Deserialize, Serialize};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{BinOp, Expr, Lit, Macro, Token};

use super::Names;
use super::around::names_of;

/// A text in parts.
pub(crate) type Text = Vec<TextPart>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum TextPart {
    Fixed(String),
    /// A constant.
    Named(Names),
    /// A part that only the running program knows.
    Hole,
}

/// The methods that give a text with no change.
const SAME: [&str; 6] = ["to_string", "to_owned", "into", "as_str", "as_ref", "trim"];

/// The words that start a part of an SQL statement.
const SQL: [&str; 21] = [
    "select", "insert", "update", "delete", "with", "replace", "merge", "truncate", "create",
    "alter", "drop", "from", "join", "left", "right", "inner", "outer", "full", "cross", "using",
    "union",
];

/// True when the text can be SQL: it starts with a word of SQL.
pub(crate) fn is_sql(text: &str) -> bool {
    let start = without_comments(text).trim_start_matches(['(', ' ', '\n', '\t', '\r']);
    let end = start
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(start.len());
    let word = start.get(..end).unwrap_or_default();
    SQL.iter().any(|own| own.eq_ignore_ascii_case(word))
}

/// The text after the comments at its start.
fn without_comments(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        let rest = if let Some(rest) = text.strip_prefix("--") {
            rest.split_once('\n').map(|(_, rest)| rest)
        } else if let Some(rest) = text.strip_prefix("/*") {
            rest.split_once("*/").map(|(_, rest)| rest)
        } else {
            return text;
        };
        text = rest.unwrap_or_default();
    }
}

/// True when a fixed part of the text can be SQL.
pub(super) fn has_sql(text: &Text) -> bool {
    match text.first() {
        Some(TextPart::Fixed(first)) => is_sql(first),
        // `format!("{SELECT} WHERE id = 1")`: the reader sees the text of
        // the constant later.
        Some(TextPart::Named(names)) => names.last().is_some_and(|last| is_constant(last)),
        Some(TextPart::Hole) => text
            .iter()
            .any(|part| matches!(part, TextPart::Fixed(part) if is_sql(part))),
        None => false,
    }
}

/// True for a name that Rust code gives to a constant.
fn is_constant(name: &str) -> bool {
    !name.contains(|c: char| c.is_lowercase()) && name.contains(|c: char| c.is_uppercase())
}

/// The text of an expression; `None` when it is no text. A path alone is a
/// text only for a constant and a route: `with_path` says so.
pub(super) fn text_of(expr: &Expr, with_path: bool) -> Option<Text> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Str(text) => Some(vec![TextPart::Fixed(text.value())]),
            _ => None,
        },
        Expr::Macro(call) => macro_text(&call.mac, &arguments(&call.mac)?),
        Expr::Binary(sum) if matches!(sum.op, BinOp::Add(_)) => {
            let mut text = text_of(&sum.left, false)?;
            text.extend(text_of(&sum.right, true).unwrap_or_else(|| vec![TextPart::Hole]));
            Some(text)
        }
        Expr::MethodCall(call)
            if call.args.is_empty() && SAME.contains(&call.method.to_string().as_str()) =>
        {
            text_of(&call.receiver, with_path)
        }
        Expr::Call(call) if call.args.len() == 1 => {
            // `String::from("…")`.
            let Expr::Path(path) = call.func.as_ref() else {
                return None;
            };
            let names = names_of(&path.path);
            let from =
                matches!(names.as_slice(), [.., own, last] if own == "String" && last == "from");
            from.then(|| text_of(call.args.first()?, with_path))?
        }
        Expr::Reference(reference) => text_of(&reference.expr, with_path),
        Expr::Paren(paren) => text_of(&paren.expr, with_path),
        Expr::Group(group) => text_of(&group.expr, with_path),
        Expr::Path(path) if with_path => Some(vec![TextPart::Named(names_of(&path.path))]),
        _ => None,
    }
}

/// The text of `concat!`, `format!` and a macro that only cleans a text,
/// with its arguments.
pub(super) fn macro_text(mac: &Macro, args: &[Expr]) -> Option<Text> {
    let name = mac.path.segments.last()?.ident.to_string();
    match name.as_str() {
        "concat" => {
            let part = |arg: &Expr| text_of(arg, true).unwrap_or_else(|| vec![TextPart::Hole]);
            Some(args.iter().flat_map(part).collect())
        }
        "format" | "formatdoc" | "format_args" => {
            let (first, args) = args.split_first()?;
            let Some(TextPart::Fixed(pattern)) = text_of(first, false)?.pop() else {
                return None;
            };
            Some(filled(&pattern, args))
        }
        "indoc" | "formatcp" | "concatcp" | "const_format" => text_of(args.first()?, false),
        _ => None,
    }
}

/// The arguments of a macro that reads as expressions.
pub(super) fn arguments(mac: &Macro) -> Option<Vec<Expr>> {
    let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
    let args = parser.parse2(mac.tokens.clone()).ok()?;
    Some(args.into_iter().collect())
}

/// The text of a pattern of `format!`, with its arguments.
fn filled(pattern: &str, args: &[Expr]) -> Text {
    let mut text = Vec::new();
    let mut fixed = String::new();
    let mut next = 0;
    let mut rest = pattern;
    while let Some(at) = rest.find(['{', '}']) {
        let (before, from) = rest.split_at(at);
        fixed.push_str(before);
        if from.starts_with("{{") || from.starts_with("}}") {
            fixed.push_str(from.get(..1).unwrap_or_default());
            rest = from.get(2..).unwrap_or_default();
            continue;
        }
        let Some((hole, after)) = from.strip_prefix('{').and_then(|from| from.split_once('}'))
        else {
            rest = from.get(1..).unwrap_or_default();
            continue;
        };
        rest = after;
        if !fixed.is_empty() {
            text.push(TextPart::Fixed(std::mem::take(&mut fixed)));
        }
        let name = hole.split(':').next().unwrap_or_default().trim();
        let arg = match name.parse::<usize>() {
            Ok(number) => args.get(number),
            Err(_) if name.is_empty() => {
                next += 1;
                args.get(next - 1)
            }
            Err(_) => args.iter().find_map(|arg| named(arg, name)),
        };
        match arg.and_then(|arg| text_of(arg, true)) {
            Some(part) => text.extend(part),
            // `{COLUMNS}`: a constant of the module, or a variable.
            None if arg.is_none() && !name.is_empty() => {
                text.push(TextPart::Named(vec![name.to_owned()]));
            }
            None => text.push(TextPart::Hole),
        }
    }
    fixed.push_str(rest);
    if !fixed.is_empty() {
        text.push(TextPart::Fixed(fixed));
    }
    text
}

/// The value of the argument `name = value`.
fn named<'e>(arg: &'e Expr, name: &str) -> Option<&'e Expr> {
    match arg {
        Expr::Assign(pair) => match pair.left.as_ref() {
            Expr::Path(path) if path.path.is_ident(name) => Some(&pair.right),
            _ => None,
        },
        _ => None,
    }
}
