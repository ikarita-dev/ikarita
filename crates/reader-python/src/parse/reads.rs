use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::address::{NAMES, STEPS, default};
use super::collect::{Collector, Piece, pieces};
use super::names::Names;
use super::{PyFile, arguments, bare, children, fixed_text, line_of, text};

mod calls;

use calls::argument;
pub(super) use calls::has_read;

/// Where a path that the code reads starts (28a, D637).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum ReadFrom {
    /// The folder of the file.
    File,
    /// `settings.BASE_DIR`, `Path.cwd()`: the App folder.
    App,
    /// `current_app.root_path`: the folder of the code that makes the app.
    Flask,
    /// `files("shop.data")`: the folder of a package.
    Package(String),
    /// A name that another file gives: `shop.config.DATA_DIR`.
    Named(String),
    /// A plain text: from the folder where the program starts.
    Plain,
}

/// One path that a call reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundRead {
    pub from: ReadFrom,
    /// The fixed path from the start, or its fixed start; it can have `..`.
    pub path: String,
    /// True when the code adds names to the fixed start.
    pub open: bool,
    pub line: u32,
}

/// The most reads of one file.
const READS: usize = 1_000;

/// `__file__` itself: its parent is the folder of the file.
const THIS_FILE: &str = "\0file";

/// A path that the code builds.
#[derive(Clone, Debug)]
struct Fixed {
    from: ReadFrom,
    path: String,
    open: bool,
}

impl Fixed {
    fn new(from: ReadFrom, path: &str) -> Self {
        Fixed {
            from,
            path: path.to_owned(),
            open: false,
        }
    }

    /// Adds a piece: a text, or nothing for one that is not fixed.
    fn add(&mut self, between: &str, piece: Option<Fixed>) {
        if self.open {
            return;
        }
        match piece.filter(|piece| piece.from == ReadFrom::Plain) {
            Some(piece) => {
                if !self.path.is_empty() {
                    self.path.push_str(between);
                }
                self.path.push_str(&piece.path);
                self.open = piece.open;
            }
            None => {
                self.path.push_str(between);
                self.open = true;
            }
        }
    }

    fn parent(mut self) -> Option<Self> {
        if self.path == THIS_FILE {
            self.path.clear();
        } else if self.open {
            return None;
        } else {
            self.path.push_str("/..");
        }
        Some(self)
    }
}

struct Reader<'c, 't, 's> {
    collector: &'c Collector<'t, 's>,
    names: &'c Names,
}

/// The names that a path followed, and its steps.
#[derive(Default)]
struct Trail {
    names: Vec<String>,
    steps: usize,
}

/// The paths of what the walk kept.
pub(super) fn reads(collector: &Collector<'_, '_>, names: &Names, file: &mut PyFile) {
    let reader = Reader { collector, names };
    for (call, scope) in &collector.calls {
        if file.reads.len() >= READS {
            return;
        }
        let Some((sure, argument)) = argument(collector, names, *call) else {
            continue;
        };
        let line = line_of(*call);
        let found = reader.fixed(argument, *scope, &mut Trail::default());
        let Some(mut path) = found.filter(|path| path.path != THIS_FILE) else {
            if sure {
                file.read_dynamic = Some(file.read_dynamic.map_or(line, |first| first.min(line)));
            }
            continue;
        };
        let plain = path.from == ReadFrom::Plain;
        if path.path.contains("://")
            || (plain && (path.path.starts_with(['/', '~']) || path.path.is_empty()))
        {
            continue;
        }
        if let Some(at) = path.path.find(['*', '?', '[']) {
            path.path.truncate(at);
            let end = path.path.rfind('/').unwrap_or(0);
            path.path.truncate(end);
        }
        file.reads.push(FoundRead {
            from: path.from,
            path: path.path,
            open: path.open,
            line,
        });
    }
}

impl<'t> Reader<'_, 't, '_> {
    /// The fixed path of an expression; `None` when even its start is not
    /// fixed.
    fn fixed(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        trail.steps += 1;
        if trail.steps > STEPS {
            return None;
        }
        let source = self.collector.source;
        let node = bare(node);
        let field = |name: &str| node.child_by_field_name(name);
        match node.kind() {
            "string" | "concatenated_string" => {
                let mut path: Option<Fixed> = None;
                for piece in pieces(node, source)? {
                    let piece = match piece {
                        Piece::Text(text) => Some(Fixed::new(ReadFrom::Plain, text)),
                        Piece::Value(value) => self.fixed(value, scope, trail),
                    };
                    match &mut path {
                        Some(path) => path.add("", piece),
                        None => path = Some(piece?),
                    }
                }
                path
            }
            "binary_operator" => {
                let mut path = self.fixed(field("left")?, scope, trail)?;
                let between = match text(field("operator")?, source) {
                    "/" => "/",
                    "+" => "",
                    _ => return None,
                };
                let piece = self.fixed(field("right")?, scope, trail);
                path.add(between, piece);
                Some(path)
            }
            "boolean_operator" => {
                let left = self.fixed(field("left")?, scope, trail);
                left.or_else(|| self.fixed(field("right")?, scope, trail))
            }
            "list" => self.fixed(children(node).first().copied()?, scope, trail),
            "identifier" | "attribute" => self.name(node, scope, trail),
            // `Path(__file__).parents[1]`
            "subscript" => {
                let value = field("value")?;
                let parents = value.child_by_field_name("attribute");
                if parents.map(|name| text(name, source)) != Some("parents") {
                    return None;
                }
                let up: usize = text(field("subscript")?, source).parse().ok()?;
                let object = value.child_by_field_name("object")?;
                let mut path = self.fixed(object, scope, trail)?;
                for _ in 0..=up.min(NAMES * 4) {
                    path = path.parent()?;
                }
                Some(path)
            }
            "call" => self.call(node, scope, trail),
            _ => None,
        }
    }

    fn name(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        let source = self.collector.source;
        let name = text(node, source);
        if name == "__file__" {
            return Some(Fixed::new(ReadFrom::File, THIS_FILE));
        }
        let own = |name: &str| self.collector.value(name, scope);
        if trail.names.len() < NAMES
            && !trail.names.iter().any(|known| known == name)
            && let Some((at, value)) = own(name)
        {
            trail.names.push(name.to_owned());
            let found = self.fixed(value, at, trail);
            trail.names.pop();
            return found;
        }
        if let Some(object) = node.child_by_field_name("object") {
            let last = node.child_by_field_name("attribute")?;
            match text(last, source) {
                "parent" => return self.fixed(object, scope, trail)?.parent(),
                "root_path" => return Some(Fixed::new(ReadFrom::Flask, "")),
                _ => {}
            }
        }
        let full = self.names.full(node, source)?;
        if full == "django.conf.settings.BASE_DIR" {
            return Some(Fixed::new(ReadFrom::App, ""));
        }
        // Only a name of an import can be in another file.
        (full != name).then(|| Fixed::new(ReadFrom::Named(full), ""))
    }

    fn joined(&self, mut path: Fixed, rest: &[Node<'t>], scope: usize, trail: &mut Trail) -> Fixed {
        for piece in rest {
            let piece = self.fixed(*piece, scope, trail);
            path.add("/", piece);
        }
        path
    }

    fn call(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        let source = self.collector.source;
        if let Some((_, value)) = default(self.collector, self.names, node) {
            return self.fixed(value, scope, trail);
        }
        let function = node.child_by_field_name("function")?;
        let full = self.names.full(function, source).unwrap_or_default();
        let given = arguments(node, source);
        let last = self.collector.called(node);
        let first = given.plain.first().copied();
        if matches!(full.as_str(), "os.getcwd" | "pathlib.Path.cwd") {
            return Some(Fixed::new(ReadFrom::App, ""));
        }
        if matches!(
            full.as_str(),
            "importlib.resources.files" | "importlib_resources.files"
        ) {
            let name = fixed_text(first?, source)?;
            return Some(Fixed::new(ReadFrom::Package(name), ""));
        }
        let of_path = full.starts_with("os.") || full.starts_with("pathlib.") || last == full;
        match last {
            "dirname" if of_path => return self.fixed(first?, scope, trail)?.parent(),
            "abspath" | "realpath" | "normpath" | "fspath" | "str" if of_path => {
                return self.fixed(first?, scope, trail);
            }
            "join" | "Path" | "PurePath" if of_path => {
                let start = self.fixed(first?, scope, trail)?;
                return Some(self.joined(start, &given.plain[1..], scope, trail));
            }
            _ => {}
        }
        // A method of a path.
        let object = function.child_by_field_name("object")?;
        match last {
            "resolve" | "absolute" | "as_posix" => self.fixed(object, scope, trail),
            "joinpath" => {
                let start = self.fixed(object, scope, trail)?;
                Some(self.joined(start, &given.plain, scope, trail))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
