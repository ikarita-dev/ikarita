use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::names::Names;
use super::{bare, children, line_of, text};

/// The sign of a part of a text that is not fixed, as in the PHP reader
/// (31e, D650).
pub(crate) const HOLE: char = '…';

/// The most expressions inside one another that count.
const DEPTH: usize = 24;

/// A small expression of the code (32f): what a route, a list of routes, a
/// command or a tool is made of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Expr {
    /// A text, with `HOLE` for each part that is not fixed.
    Text(String),
    /// The full name of something else, as `Names` gives it.
    Name(String),
    /// Expressions with a `+` between them, or the parts of an f-string.
    Join(Vec<Expr>),
    /// A list, a tuple or a set.
    List(Vec<Expr>),
    /// `*items` in a list.
    Star(Box<Expr>),
    Map(Vec<(Expr, Expr)>),
    Call(Box<Call>),
    /// One of two values: `a if x else b`.
    Either(Vec<Expr>),
    /// Each value of a list: the name of a `for`.
    Each(Box<Expr>),
    Lambda,
    Other,
}

/// One call.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Call {
    /// The full name of the function; empty for a call of a call.
    pub name: String,
    /// What a call of a call calls: `cache_page(60)` of
    /// `cache_page(60)(view)`.
    pub on: Option<Expr>,
    pub args: Vec<Expr>,
    pub named: Vec<(String, Expr)>,
    pub line: u32,
}

impl Expr {
    #[cfg(test)]
    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Expr::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The items of a list; the expression itself for each other one.
    pub(crate) fn items(&self) -> &[Expr] {
        match self {
            Expr::List(items) => items,
            other => std::slice::from_ref(other),
        }
    }
}

impl Call {
    /// The last name of the function: `route` of `app.main.bp.route`.
    pub(crate) fn last(&self) -> &str {
        self.name.rsplit('.').next().unwrap_or_default()
    }

    /// What the function is a method of: `app.main.bp`.
    pub(crate) fn object(&self) -> &str {
        self.name.rsplit_once('.').map_or("", |(object, _)| object)
    }

    pub(crate) fn of(&self, names: &[&str]) -> Option<&Expr> {
        self.named
            .iter()
            .find(|(name, _)| names.contains(&name.as_str()))
            .map(|(_, value)| value)
    }

    /// The argument at the place, else with one of the names.
    pub(crate) fn at(&self, place: usize, names: &[&str]) -> Option<&Expr> {
        self.args.get(place).or_else(|| self.of(names))
    }
}

/// Reads expressions; it stops at the end of its count, so that hostile
/// code cannot make a file grow.
pub(super) struct Eval<'a> {
    pub source: &'a str,
    pub names: &'a Names,
    pub left: &'a mut usize,
}

impl Eval<'_> {
    pub(super) fn expr(&mut self, node: Node<'_>) -> Expr {
        self.at(node, DEPTH)
    }

    fn all(&mut self, nodes: Vec<Node<'_>>, depth: usize) -> Vec<Expr> {
        nodes.into_iter().map(|node| self.at(node, depth)).collect()
    }

    fn at(&mut self, node: Node<'_>, depth: usize) -> Expr {
        let node = bare(node);
        let Some(depth) = depth.checked_sub(1) else {
            return Expr::Other;
        };
        if *self.left == 0 {
            return Expr::Other;
        }
        *self.left -= 1;
        match node.kind() {
            "string" => self.string(node, depth),
            "concatenated_string" => join(self.all(children(node), depth)),
            "identifier" | "attribute" => self
                .names
                .full(node, self.source)
                .map_or(Expr::Other, Expr::Name),
            "true" => Expr::Name("True".to_owned()),
            "false" => Expr::Name("False".to_owned()),
            "none" => Expr::Name("None".to_owned()),
            "lambda" => Expr::Lambda,
            "list" | "tuple" | "set" => Expr::List(self.all(children(node), depth)),
            "list_splat" => children(node).first().map_or(Expr::Other, |inner| {
                Expr::Star(Box::new(self.at(*inner, depth)))
            }),
            "dictionary" => Expr::Map(
                children(node)
                    .into_iter()
                    .filter_map(|pair| {
                        let key = pair.child_by_field_name("key")?;
                        let value = pair.child_by_field_name("value")?;
                        Some((self.at(key, depth), self.at(value, depth)))
                    })
                    .collect(),
            ),
            "binary_operator" => {
                let sign = node
                    .child_by_field_name("operator")
                    .map_or("", |sign| text(sign, self.source));
                match (
                    sign,
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) {
                    ("+", Some(left), Some(right)) => {
                        join(vec![self.at(left, depth), self.at(right, depth)])
                    }
                    _ => Expr::Other,
                }
            }
            "conditional_expression" => match children(node).as_slice() {
                [yes, _, no] => Expr::Either(vec![self.at(*yes, depth), self.at(*no, depth)]),
                _ => Expr::Other,
            },
            "await" => children(node)
                .first()
                .map_or(Expr::Other, |inner| self.at(*inner, depth)),
            "call" => Expr::Call(Box::new(self.call(node, depth))),
            _ => Expr::Other,
        }
    }

    pub(super) fn call(&mut self, node: Node<'_>, depth: usize) -> Call {
        let function = node.child_by_field_name("function");
        let name = function.and_then(|function| self.names.full(function, self.source));
        let on = match (&name, function) {
            (None, Some(function)) => match function.kind() {
                "call" => Some(self.at(function, depth)),
                // `View.as_view().method`: the name of the method stays.
                _ => None,
            },
            _ => None,
        };
        let given = super::arguments(node, self.source);
        Call {
            name: name.unwrap_or_default(),
            on,
            args: self.all(given.plain, depth),
            named: given
                .named
                .into_iter()
                .map(|(name, value)| (name.to_owned(), self.at(value, depth)))
                .collect(),
            line: line_of(node),
        }
    }

    /// A string; an f-string is a join of its parts.
    fn string(&mut self, node: Node<'_>, depth: usize) -> Expr {
        let mut parts: Vec<Expr> = Vec::new();
        let mut braces = false;
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            match child.kind() {
                "string_start" => {
                    let start = text(child, self.source).to_ascii_lowercase();
                    if start.contains('b') {
                        return Expr::Other;
                    }
                    braces = start.contains('f');
                }
                "string_end" => {}
                "string_content" => {
                    parts.push(Expr::Text(plain(text(child, self.source), braces)));
                }
                "interpolation" => {
                    let inner = child.child_by_field_name("expression");
                    let format = child.child_by_field_name("format_specifier").is_some();
                    parts.push(match inner {
                        Some(inner) if !format => self.at(inner, depth),
                        _ => Expr::Other,
                    });
                }
                _ => {}
            }
        }
        join(parts)
    }
}

/// The text of a string with its simple escapes; `{{` of an f-string is `{`.
fn plain(text: &str, braces: bool) -> String {
    let text = text.replace("\\'", "'").replace("\\\"", "\"");
    if braces {
        text.replace("{{", "{").replace("}}", "}")
    } else {
        text
    }
}

/// The parts as one expression: texts that stand side by side are one.
fn join(parts: Vec<Expr>) -> Expr {
    let mut out: Vec<Expr> = Vec::new();
    for part in parts {
        let inner = match part {
            Expr::Join(inner) => inner,
            other => vec![other],
        };
        for part in inner {
            match (out.last_mut(), part) {
                (Some(Expr::Text(before)), Expr::Text(text)) => before.push_str(&text),
                (_, part) => out.push(part),
            }
        }
    }
    match out.len() {
        0 => Expr::Text(String::new()),
        1 => out.remove(0),
        _ => Expr::Join(out),
    }
}
