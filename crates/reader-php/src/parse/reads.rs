use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::address::{NAMES, STEPS, called};
use super::collect::{Collector, member, values};
use super::{PhpFile, line_of, text};

/// Where a path that the code reads starts (28a, D583).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum ReadFrom {
    /// The App folder: `base_path()`, `%kernel.project_dir%`.
    App,
    /// The folder of the file, this many folders up.
    File(u32),
    /// A constant of CakePHP: `ROOT`, `CONFIG`.
    Cake,
    /// A plain text: from the folder that PHP runs in.
    Plain,
}

/// One path that a call reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundRead {
    pub from: ReadFrom,
    /// The fixed path from the start, or its fixed start.
    pub path: String,
    /// True when the code adds names to the fixed start.
    pub open: bool,
    pub line: u32,
}

/// The functions whose first argument is a path.
const FUNCTIONS: [&str; 9] = [
    "file_get_contents",
    "file",
    "fopen",
    "readfile",
    "scandir",
    "glob",
    "opendir",
    "parse_ini_file",
    "simplexml_load_file",
];
const CLASSES: [&str; 3] = [
    "DirectoryIterator",
    "RecursiveDirectoryIterator",
    "SplFileObject",
];
/// The static calls: the class and its methods.
const STATIC: [(&str, &[&str]); 2] = [
    (
        "File",
        &[
            "get",
            "json",
            "files",
            "allFiles",
            "glob",
            "lines",
            "directories",
        ],
    ),
    ("Yaml", &["parseFile"]),
];
/// The functions of Laravel with their folder from the App folder.
const HELPERS: [(&str, &str); 6] = [
    ("base_path", ""),
    ("resource_path", "resources"),
    ("app_path", "app"),
    ("database_path", "database"),
    ("public_path", "public"),
    ("config_path", "config"),
];
/// The constants of CakePHP with their folder.
const CONSTANTS: [(&str, &str); 5] = [
    ("ROOT", ""),
    ("CONFIG", "config"),
    ("RESOURCES", "resources"),
    ("WWW_ROOT", "webroot"),
    ("APP", "src"),
];
const PROJECT: &str = "kernel.project_dir";

/// True when the text of a file can hold one of the calls: one look at the
/// name before each `(`.
pub(super) fn has_read(source: &str) -> bool {
    source.match_indices('(').any(|(at, _)| {
        let before = &source[..at];
        let start = before
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
            .last()
            .map_or(at, |(start, _)| start);
        let (on, name) = before.split_at(start);
        match name {
            "" => false,
            "in" => on.ends_with("->"),
            _ if FUNCTIONS.contains(&name) => !on.ends_with("->") && !on.ends_with("::"),
            _ if CLASSES.contains(&name) => true,
            _ => STATIC.iter().any(|(class, methods)| {
                methods.contains(&name) && on.ends_with(&format!("{class}::"))
            }),
        }
    })
}

/// A path as far as the code fixes it.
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

    /// A text; `%kernel.project_dir%/content` starts at the App folder.
    fn text(path: &str) -> Self {
        match path.strip_prefix("%kernel.project_dir%") {
            Some(rest) => Fixed::new(ReadFrom::App, rest),
            None if path == PROJECT => Fixed::new(ReadFrom::App, ""),
            None => Fixed::new(ReadFrom::Plain, path),
        }
    }

    /// Adds the next piece, or ends the fixed part: a name that the code can
    /// still make longer does not count.
    fn add(&mut self, piece: Option<Fixed>) {
        if self.open {
            return;
        }
        if let Some(piece) = piece {
            self.path.push_str(&piece.path);
            self.open = piece.open;
        } else {
            self.path.truncate(self.path.rfind('/').unwrap_or(0));
            self.open = true;
        }
    }
}

struct Reader<'c, 't, 's> {
    collector: &'c Collector<'t>,
    source: &'s str,
}

/// The names that a path followed, and its steps.
#[derive(Default)]
struct Trail {
    names: HashSet<String>,
    steps: usize,
}

/// The paths of what the walk kept, into the facts of the file.
pub(super) fn reads(collector: &Collector<'_>, source: &str, file: &mut PhpFile) {
    let reader = Reader { collector, source };
    for (call, scope) in &collector.calls {
        let Some((sure, argument)) = reader.argument(*call) else {
            continue;
        };
        let line = line_of(*call);
        let Some(mut path) = reader.fixed(argument, *scope, &mut Trail::default()) else {
            if sure {
                file.read_dynamic = Some(file.read_dynamic.map_or(line, |first| first.min(line)));
            }
            continue;
        };
        let plain = path.from == ReadFrom::Plain;
        if path.path.contains("://") || (plain && (!sure || path.path.starts_with('/'))) {
            continue;
        }
        if matches!(called(*call, source), "glob" | "in") {
            let fixed = |piece: &&str| !piece.contains(['*', '?', '[', '{']);
            let pieces: Vec<&str> = path.path.split('/').take_while(fixed).collect();
            path.path = pieces.join("/");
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
    /// The path argument of a call that reads; true for a call that always
    /// reads a file. A file that the code opens to write is no read.
    fn argument(&self, call: Node<'t>) -> Option<(bool, Node<'t>)> {
        let name = called(call, self.source);
        let sure = match call.kind() {
            "function_call_expression" => FUNCTIONS.contains(&name),
            "object_creation_expression" => CLASSES.contains(&name),
            "scoped_call_expression" => {
                let class = text(call.child_by_field_name("scope")?, self.source);
                let class = class.rsplit('\\').next().unwrap_or(class);
                STATIC
                    .iter()
                    .any(|(known, methods)| *known == class && methods.contains(&name))
            }
            // `$finder->in(__DIR__ . '/content')`: only with a start.
            _ if name == "in" => return Some((false, *values(call).first()?)),
            _ => false,
        };
        let values = values(call);
        let writes = name == "fopen"
            && values
                .get(1)
                .is_some_and(|mode| text(*mode, self.source).contains(['w', 'a', 'x', 'c']));
        (sure && !writes).then_some((true, *values.first()?))
    }

    /// The fixed path of an expression in a function; `None` when even its
    /// start is not fixed.
    fn fixed(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        trail.steps += 1;
        if trail.steps > STEPS {
            return None;
        }
        let field = |name: &str| node.child_by_field_name(name);
        match node.kind() {
            "string" | "encapsed_string" => self.string(node, scope, trail),
            "binary_expression" => {
                let (left, right) = (field("left")?, field("right")?);
                match text(field("operator")?, self.source) {
                    "." => {
                        let mut path = self.fixed(left, scope, trail)?;
                        path.add(self.piece(right, scope, trail));
                        Some(path)
                    }
                    "??" => self.fixed(right, scope, trail),
                    _ => None,
                }
            }
            "parenthesized_expression" => self.fixed(node.named_child(0)?, scope, trail),
            "name" => {
                let name = text(node, self.source);
                if name == "__DIR__" {
                    return Some(Fixed::new(ReadFrom::File(0), ""));
                }
                if matches!(name, "DIRECTORY_SEPARATOR" | "DS") {
                    return Some(Fixed::text("/"));
                }
                let (_, folder) = CONSTANTS.iter().find(|(known, _)| *known == name)?;
                // Each one ends with `/`, but not `ROOT`.
                let end = if folder.is_empty() { "" } else { "/" };
                Some(Fixed::new(ReadFrom::Cake, &format!("{folder}{end}")))
            }
            "function_call_expression" => self.function(node, scope, trail),
            "member_call_expression" => {
                let values = values(node);
                let project = match called(node, self.source) {
                    "getProjectDir" => true,
                    "getParameter" => values.first().is_some_and(|name| {
                        text(*name, self.source).trim_matches(['"', '\'']) == PROJECT
                    }),
                    _ => false,
                };
                project.then(|| Fixed::new(ReadFrom::App, ""))
            }
            "variable_name" => self.bound(text(node, self.source).to_owned(), scope, trail),
            "member_access_expression" => {
                (text(field("object")?, self.source) == "$this").then_some(())?;
                self.bound(member(text(field("name")?, self.source)), scope, trail)
            }
            "class_constant_access_expression" => {
                let class = text(node.named_child(0)?, self.source);
                matches!(class, "self" | "static").then_some(())?;
                let name = text(node.named_child(1)?, self.source).to_owned();
                self.bound(name, scope, trail)
            }
            _ => None,
        }
    }

    fn bound(&self, name: String, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        if trail.names.len() >= NAMES || !trail.names.insert(name.clone()) {
            return None;
        }
        let found = self
            .collector
            .binding(&name, scope)
            .and_then(|(at, value)| self.fixed(value, at, trail));
        trail.names.remove(&name);
        found
    }

    /// `base_path('content')`, `dirname(__DIR__)`, `realpath(…)`.
    fn function(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        let name = called(node, self.source);
        let values = values(node);
        if let Some((_, folder)) = HELPERS.iter().find(|(known, _)| *known == name) {
            let mut path = Fixed::new(ReadFrom::App, folder);
            if let Some(value) = values.first() {
                path.path.push('/');
                path.add(self.piece(*value, scope, trail));
            }
            return Some(path);
        }
        match name {
            "realpath" | "rtrim" => self.fixed(*values.first()?, scope, trail),
            // The default, a path or an address.
            "env" | "getenv" => self.fixed(*values.get(1)?, scope, trail),
            "dirname" => {
                let up: u32 = match values.get(1) {
                    Some(value) => text(*value, self.source).parse().ok()?,
                    None => 1,
                };
                if text(*values.first()?, self.source) == "__FILE__" {
                    return Some(Fixed::new(ReadFrom::File(up.checked_sub(1)?), ""));
                }
                let of = self.fixed(values[0], scope, trail)?;
                match of.from {
                    ReadFrom::File(from) if of.path.is_empty() => {
                        Some(Fixed::new(ReadFrom::File(from.checked_add(up)?), ""))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// A piece that comes after the start of a path.
    fn piece(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        let piece = self.fixed(node, scope, trail)?;
        (piece.from == ReadFrom::Plain && !piece.path.is_empty()).then_some(piece)
    }

    /// A string: its fixed text up to the first value that is not fixed.
    fn string(&self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Fixed> {
        let mut path: Option<Fixed> = None;
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            let written = text(child, self.source);
            match (&mut path, child.kind()) {
                (_, "escape_sequence") => return None,
                (None, "string_content") => path = Some(Fixed::text(written)),
                (Some(path), "string_content") => path.add(Some(Fixed::text(written))),
                (None, _) => path = Some(self.fixed(child, scope, trail)?),
                (Some(path), _) => path.add(self.piece(child, scope, trail)),
            }
        }
        path
    }
}

#[cfg(test)]
mod tests;
