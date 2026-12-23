//! The calls of one Ruby file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::address::{NAMES, STEPS, positional, receiver};
use super::collect::Collector;
use super::{RbFile, line_of, text};

/// Where a path starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Start {
    /// The App folder: `Rails.root`, or a plain string.
    App,
    /// The folder of the file: `__dir__`, `File.dirname(__FILE__)`.
    File,
}

/// One path that a call reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundRead {
    pub start: Start,
    /// The fixed path from the start, or its fixed start.
    pub path: String,
    /// True when the code adds names to the fixed start.
    pub open: bool,
    pub line: u32,
}

/// The calls whose first argument is a path (28a), as the code writes
/// them.
const READS: [(&str, &str); 10] = [
    ("File", "read"),
    ("File", "readlines"),
    ("File", "open"),
    ("File", "foreach"),
    ("Dir", "glob"),
    ("Dir", "children"),
    ("Dir", "each_child"),
    ("Dir", "[]"),
    ("YAML", "load_file"),
    ("JSON", "load_file"),
];

/// True when the text of a file can hold one of the calls.
pub(super) fn has_read(source: &str) -> bool {
    ["File.", "Dir.", "Dir[", "YAML.load_file", "JSON.load_file"]
        .iter()
        .any(|name| source.contains(name))
}

/// A path as far as the code fixes it.
struct Fixed {
    start: Start,
    path: String,
    open: bool,
    /// An absolute path of the computer: never in the repository.
    absolute: bool,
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

    /// Adds the text of the next piece, or ends the fixed part: a name that
    /// the code can still make longer does not count.
    fn add(&mut self, piece: Option<&str>) {
        if self.open {
            return;
        }
        if let Some(piece) = piece {
            self.path.push_str(piece);
        } else {
            self.path.truncate(self.path.rfind('/').unwrap_or(0));
            self.open = true;
        }
    }
}

struct Reader<'c, 't> {
    collector: &'c Collector<'t>,
    source: &'t str,
}

/// The names that a path followed, and its steps.
#[derive(Default)]
struct Trail<'t> {
    names: HashSet<&'t str>,
    steps: usize,
}

/// The paths of what the walk kept, into the facts of the file.
pub(super) fn reads<'t>(collector: &Collector<'t>, source: &'t str, file: &mut RbFile) {
    let reader = Reader { collector, source };
    for (call, scope) in &collector.calls {
        let Some((name, argument)) = reader.argument(*call) else {
            continue;
        };
        let line = line_of(*call);
        let Some(mut path) = reader.fixed(argument, *scope, &mut Trail::default()) else {
            let first = file.read_dynamic.is_none_or(|first| line < first);
            file.read_dynamic = if first { Some(line) } else { file.read_dynamic };
            continue;
        };
        if path.absolute {
            continue;
        }
        if matches!(name, "glob" | "[]") {
            let glob = |piece: &&str| !piece.contains(['*', '?', '[', '{']);
            let pieces: Vec<&str> = path.path.split('/').take_while(glob).collect();
            path.path = pieces.join("/");
        }
        file.reads.push(FoundRead {
            start: path.start,
            path: path.path,
            open: path.open,
            line,
        });
    }
}

impl<'t> Reader<'_, 't> {
    /// The name and the path argument of a call of the list. A file that
    /// the code opens to write is no read.
    fn argument(&self, call: Node<'t>) -> Option<(&'static str, Node<'t>)> {
        let (on, name, arguments) = if call.kind() == "element_reference" {
            let object = call.child_by_field_name("object")?;
            let first = call.named_child(1)?;
            (text(object, self.source), "[]", vec![first])
        } else {
            let method = text(call.child_by_field_name("method")?, self.source);
            (receiver(call, self.source)?, method, positional(call))
        };
        let (_, name) = READS
            .iter()
            .find(|(class, method)| *class == on && *method == name)?;
        let writes = *name == "open"
            && arguments
                .get(1)
                .is_some_and(|mode| text(*mode, self.source).contains(['w', 'a']));
        let first = arguments.first()?;
        (!writes).then_some((name, *first))
    }

    /// The fixed path of an expression in a scope; `None` when even its
    /// start is not fixed.
    fn fixed(&self, node: Node<'t>, scope: usize, trail: &mut Trail<'t>) -> Option<Fixed> {
        trail.steps += 1;
        if trail.steps > STEPS {
            return None;
        }
        match node.kind() {
            "string" => self.string(node, scope, trail),
            "binary" => {
                let (left, right) = (
                    node.child_by_field_name("left")?,
                    node.child_by_field_name("right")?,
                );
                match text(node.child_by_field_name("operator")?, self.source) {
                    "+" => {
                        let mut path = self.fixed(left, scope, trail)?;
                        path.add(self.piece(right, scope, trail).as_deref());
                        Some(path)
                    }
                    "||" | "or" => self.fixed(right, scope, trail),
                    _ => None,
                }
            }
            "parenthesized_statements" => self.fixed(node.named_child(0)?, scope, trail),
            "call" => self.call(node, scope, trail),
            "identifier" | "constant" => {
                let name = text(node, self.source);
                if name == "__dir__" {
                    return Some(Fixed::new(Start::File, String::new()));
                }
                if trail.names.len() >= NAMES || !trail.names.insert(name) {
                    return None;
                }
                let found = self
                    .collector
                    .binding(name, scope)
                    .and_then(|(at, value)| self.fixed(value, at, trail));
                trail.names.remove(name);
                found
            }
            _ => None,
        }
    }

    /// `Rails.root`, `File.dirname(__FILE__)`, `File.join(…)` and `join` of
    /// a path that is fixed; `to_s` and `freeze` change nothing.
    fn call(&self, node: Node<'t>, scope: usize, trail: &mut Trail<'t>) -> Option<Fixed> {
        let on = node.child_by_field_name("receiver");
        let method = text(node.child_by_field_name("method")?, self.source);
        let arguments = positional(node);
        let mut rest = arguments.into_iter();
        let mut path = match (receiver(node, self.source), method) {
            (None, "__dir__") => return Some(Fixed::new(Start::File, String::new())),
            (Some("Rails"), "root") => return Some(Fixed::new(Start::App, String::new())),
            (Some("File"), "dirname") => {
                let file = rest.next().map(|first| text(first, self.source));
                return (file == Some("__FILE__")).then(|| Fixed::new(Start::File, String::new()));
            }
            (Some("File"), "join") => self.fixed(rest.next()?, scope, trail)?,
            (Some(_), "join") if on?.kind() != "array" => self.fixed(on?, scope, trail)?,
            (Some(_), "to_s" | "freeze") => return self.fixed(on?, scope, trail),
            _ => return None,
        };
        for argument in rest {
            path.add(Some("/"));
            path.add(self.piece(argument, scope, trail).as_deref());
        }
        Some(path)
    }

    /// The text of a piece that comes after the start of a path.
    fn piece(&self, node: Node<'t>, scope: usize, trail: &mut Trail<'t>) -> Option<String> {
        let piece = self.fixed(node, scope, trail)?;
        (piece.start == Start::App && !piece.open && !piece.path.is_empty()).then_some(piece.path)
    }

    /// A string: its fixed text up to the first value that is not fixed.
    fn string(&self, node: Node<'t>, scope: usize, trail: &mut Trail<'t>) -> Option<Fixed> {
        let mut path: Option<Fixed> = None;
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match (&mut path, child.kind()) {
                (None, "string_content") => {
                    path = Some(Fixed::new(Start::App, text(child, self.source).to_owned()));
                }
                (Some(path), "string_content") => path.add(Some(text(child, self.source))),
                (None, "interpolation") => {
                    path = Some(self.fixed(child.named_child(0)?, scope, trail)?);
                }
                (Some(path), "interpolation") => {
                    let piece = child
                        .named_child(0)
                        .and_then(|value| self.piece(value, scope, trail));
                    path.add(piece.as_deref());
                }
                _ => return None,
            }
        }
        path
    }
}

#[cfg(test)]
mod tests;
