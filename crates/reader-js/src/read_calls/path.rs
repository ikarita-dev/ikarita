//! The path of an expression, as far as the code fixes it (28a): a string, a template, `+`, `path.join`, `path.resolve` and the names of the same file.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{Module, Reader, Start};
use crate::address::NAMES;
use crate::parse::{fixed_text, is_meta, text};

/// The most steps of one path: a made-up file with names that name each
/// other many times gives no path.
const STEPS: usize = 64;

/// The names that a path follows now, and its steps.
#[derive(Default)]
struct Trail<'t> {
    names: HashSet<&'t str>,
    steps: usize,
}

/// A path as far as the code fixes it.
#[derive(Clone, Debug)]
pub(super) struct Fixed {
    pub start: Start,
    pub path: String,
    pub open: bool,
    /// An absolute path of the computer: never in the repository.
    pub absolute: bool,
}

impl Fixed {
    fn new(start: Start, path: String) -> Self {
        Fixed {
            start,
            absolute: start == Start::App && path.starts_with('/'),
            path,
            open: false,
        }
    }

    /// Ends the fixed part: a name that the code can still make longer
    /// does not count.
    fn end(&mut self) {
        self.path.truncate(self.path.rfind('/').unwrap_or(0));
        self.open = true;
    }

    /// Adds the text of the next piece, or ends the fixed part.
    fn add(&mut self, piece: Option<&str>) {
        if self.open {
            return;
        }
        match piece {
            Some(piece) => self.path.push_str(piece),
            None => self.end(),
        }
    }
}

impl<'t> Reader<'_, 't> {
    /// The path of the argument of a call; `None` when it is not fixed.
    pub(super) fn path(&self, node: Node<'t>) -> Option<Fixed> {
        self.fixed(node, &mut Trail::default())
    }

    /// The fixed path of an expression; `None` when even its start is not
    /// fixed.
    fn fixed(&self, node: Node<'t>, trail: &mut Trail<'t>) -> Option<Fixed> {
        trail.steps += 1;
        if trail.steps > STEPS {
            return None;
        }
        match node.kind() {
            "string" => Some(Fixed::new(Start::App, fixed_text(node, self.source)?)),
            "template_string" => self.template(node, trail),
            "binary_expression" => {
                let (left, right) = (
                    node.child_by_field_name("left")?,
                    node.child_by_field_name("right")?,
                );
                match text(node.child_by_field_name("operator")?, self.source) {
                    "+" => {
                        let mut path = self.fixed(left, trail)?;
                        path.add(self.piece(right, trail).as_deref());
                        Some(path)
                    }
                    "??" | "||" => self.fixed(right, trail),
                    _ => None,
                }
            }
            "call_expression" => {
                let function = node.child_by_field_name("function")?;
                if text(function, self.source) == "process.cwd" {
                    return Some(Fixed::new(Start::App, String::new()));
                }
                match self.function(function)? {
                    (Module::Path, "join" | "resolve") => {
                        self.join(node.child_by_field_name("arguments")?, trail)
                    }
                    _ => None,
                }
            }
            "member_expression" if is_meta(node, self.source, "dirname") => {
                Some(Fixed::new(Start::File, String::new()))
            }
            "parenthesized_expression"
            | "await_expression"
            | "non_null_expression"
            | "as_expression"
            | "satisfies_expression" => self.fixed(node.named_child(0)?, trail),
            "identifier" => {
                let name = text(node, self.source);
                if name == "__dirname" {
                    return Some(Fixed::new(Start::File, String::new()));
                }
                if trail.names.len() >= NAMES || !trail.names.insert(name) {
                    return None;
                }
                let found = self
                    .collector
                    .binding(node, name)
                    .and_then(|value| self.fixed(value, trail));
                trail.names.remove(name);
                found
            }
            _ => None,
        }
    }

    /// The text of a piece that comes after the start of a path.
    fn piece(&self, node: Node<'t>, trail: &mut Trail<'t>) -> Option<String> {
        let piece = self.fixed(node, trail)?;
        (piece.start == Start::App && !piece.open && !piece.path.is_empty()).then_some(piece.path)
    }

    /// `path.join(a, b)` and `path.resolve(a, b)`.
    fn join(&self, arguments: Node<'t>, trail: &mut Trail<'t>) -> Option<Fixed> {
        let mut cursor = arguments.walk();
        let mut list = arguments
            .named_children(&mut cursor)
            .filter(|node| node.kind() != "comment");
        let mut path = self.fixed(list.next()?, trail)?;
        for argument in list {
            path.add(Some("/"));
            path.add(self.piece(argument, trail).as_deref());
        }
        Some(path)
    }

    /// A template: its fixed text up to the first value that is not fixed.
    fn template(&self, node: Node<'t>, trail: &mut Trail<'t>) -> Option<Fixed> {
        let mut cursor = node.walk();
        let mut path: Option<Fixed> = None;
        for child in node.named_children(&mut cursor) {
            let literal = match child.kind() {
                "string_fragment" => Some(text(child, self.source).to_owned()),
                "escape_sequence" => Some(crate::literal::escape(text(child, self.source))),
                _ => None,
            };
            match (&mut path, literal) {
                (None, Some(literal)) => path = Some(Fixed::new(Start::App, literal)),
                (None, None) => path = Some(self.fixed(child.named_child(0)?, trail)?),
                (Some(path), Some(literal)) => path.add(Some(&literal)),
                (Some(path), None) => {
                    let piece = child
                        .named_child(0)
                        .and_then(|value| self.piece(value, trail));
                    path.add(piece.as_deref());
                }
            }
        }
        path
    }
}
