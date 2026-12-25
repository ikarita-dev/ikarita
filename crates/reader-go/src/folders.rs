//! The folders that one Go file reads or serves (28a, "The second release"): the calls of `os`, `io/ioutil` and `path/filepath`, `//go:embed`, and the static folders of `net/http`, Gin, Echo and Fiber, with the path where the code serves each one.
//!
//! What a variable of `//go:embed` is for can be in another file or package:
//! the reader resolves it when all the files are read (`uses`).

use std::collections::HashMap;

use ikarita_model::FolderUse;
use tree_sitter::{Node, Tree};

use crate::parse::Import;
use crate::patterns::{
    call_name, default_name, field_children, is_library, items, line, string_literal, text, unparen,
};

mod embed;
mod mount;
mod path;
mod resolve;

pub(crate) use embed::{Embed, Flow, Sink};
pub(crate) use resolve::folder_calls;

/// One path of a running program: it starts where the program starts.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoPath {
    pub path: String,
    pub open: bool,
    pub used: FolderUse,
    pub line: u32,
}

/// A served folder whose path has a name of another file or a value of the
/// running program: its line, and the path where the code serves it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OpenServe {
    pub line: u32,
    pub at: Option<String>,
}

/// The folders of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoFolders {
    pub paths: Vec<GoPath>,
    /// The first line of a read whose path is not a fixed text.
    pub read_dynamic: Option<u32>,
    /// The served folders whose path this file alone does not say.
    pub serve_open: Vec<OpenServe>,
    pub embeds: Vec<Embed>,
    pub flows: Vec<Flow>,
    pub sinks: Vec<Sink>,
}

/// A file with none of these texts names no folder.
const SIGNS: [&str; 14] = [
    "go:embed",
    "ReadFile",
    "ReadDir",
    "os.Open",
    "DirFS",
    "filepath.",
    "FileServer",
    "ServeFile",
    "http.Dir",
    "http.FS",
    ".Static",
    "static.",
    "ParseFS",
    ".File(",
];

/// The functions that read the path of their first argument, by the import
/// path of their package.
const READS: [(&str, &[&str]); 3] = [
    ("os", &["ReadFile", "ReadDir", "Open", "DirFS"]),
    ("io/ioutil", &["ReadFile", "ReadDir"]),
    ("path/filepath", &["Glob", "Walk", "WalkDir"]),
];

const FUNCTIONS: [&str; 3] = ["function_declaration", "method_declaration", "func_literal"];

/// One file while the reader looks for its folders.
struct Look<'t> {
    source: &'t str,
    root: Node<'t>,
    /// Each local name of an import, with its path.
    imports: HashMap<&'t str, &'t str>,
    /// The values of each name, with the function that holds it (the root
    /// for the package).
    bindings: HashMap<&'t str, Vec<(usize, Node<'t>)>>,
    /// The places where a plain name is an argument, by function and name.
    arguments: HashMap<&'t str, Vec<Node<'t>>>,
}

fn lowest(first: &mut Option<u32>, at: u32) {
    *first = Some(first.map_or(at, |old| old.min(at)));
}

/// The folders of a file with no syntax error.
pub(crate) fn folders(tree: &Tree, source: &str, imports: &[Import]) -> GoFolders {
    let mut found = GoFolders::default();
    if !SIGNS.iter().any(|sign| source.contains(sign)) {
        return found;
    }
    let mut look = Look {
        source,
        root: tree.root_node(),
        imports: HashMap::new(),
        bindings: HashMap::new(),
        arguments: HashMap::new(),
    };
    for import in imports {
        if let Some(path) = import.path.as_deref() {
            let whole = tree_text(source, path);
            let name = import
                .name
                .as_deref()
                .map_or_else(|| whole.map(default_name), |name| tree_text(source, name));
            if let (Some(name), Some(path)) = (name, whole) {
                look.imports.insert(name, path);
            }
        }
    }
    let mut calls = Vec::new();
    look.collect(&mut calls);
    for call in calls {
        look.call(call, &mut found);
    }
    look.embeds(&mut found);
    found
}

/// The same text, from the source: the names of a file live as long as it.
fn tree_text<'t>(source: &'t str, text: &str) -> Option<&'t str> {
    let at = source.find(text)?;
    source.get(at..at + text.len())
}

impl<'t> Look<'t> {
    /// The bindings and the plain arguments of the file, and its calls.
    fn collect(&mut self, calls: &mut Vec<Node<'t>>) {
        // The functions around the node, each with its end: the nodes come
        // in the order of the source, and a search of the parent is slow.
        let mut functions: Vec<(usize, usize)> = Vec::new();
        for node in crate::patterns::nodes(self.root) {
            while functions
                .last()
                .is_some_and(|(end, _)| *end <= node.start_byte())
            {
                functions.pop();
            }
            match node.kind() {
                kind if FUNCTIONS.contains(&kind) => functions.push((node.end_byte(), node.id())),
                "const_spec" | "var_spec" | "short_var_declaration" | "assignment_statement" => {
                    let (left, right) = if matches!(node.kind(), "const_spec" | "var_spec") {
                        ("name", "value")
                    } else {
                        ("left", "right")
                    };
                    let mut names = field_children(node, left);
                    if let [list] = names.as_slice()
                        && list.kind() == "expression_list"
                    {
                        names = items(*list);
                    }
                    let values = node.child_by_field_name(right).map(items);
                    let values = values.unwrap_or_default();
                    let scope = functions.last().map_or(self.root.id(), |(_, id)| *id);
                    // `sub, err := fs.Sub(…)`: the first name has the value.
                    let pairs = if values.len() == 1 { 1 } else { names.len() };
                    for (name, value) in names.into_iter().zip(values).take(pairs) {
                        if name.kind() == "identifier" {
                            self.bindings
                                .entry(text(name, self.source))
                                .or_default()
                                .push((scope, value));
                        }
                    }
                }
                "call_expression" => {
                    calls.push(node);
                    let list = node.child_by_field_name("arguments").map(items);
                    for argument in list.unwrap_or_default() {
                        if argument.kind() == "identifier" {
                            self.arguments
                                .entry(text(argument, self.source))
                                .or_default()
                                .push(argument);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The function around a node.
    fn function(&self, node: Node<'t>) -> Option<Node<'t>> {
        std::iter::successors(node.parent(), Node::parent)
            .find(|node| FUNCTIONS.contains(&node.kind()))
    }

    /// The value of a name, from the function around `at` outwards, with
    /// the function that holds it.
    fn binding(&self, at: Node<'t>, name: &str) -> Option<(usize, Node<'t>)> {
        let found = self.bindings.get(name)?;
        let mut next = self.function(at);
        while let Some(function) = next {
            if let Some(item) = found.iter().find(|(scope, _)| *scope == function.id()) {
                return Some(*item);
            }
            next = self.function(function);
        }
        let root = self.root.id();
        found.iter().find(|(scope, _)| *scope == root).copied()
    }

    /// The import path and the name of a call `<pkg>.<name>(…)`; the empty
    /// text for a method of a value or a function of this package.
    fn named(&self, call: Node<'t>) -> Option<(&'t str, &'t str)> {
        let (operand, name) = call_name(call, self.source)?;
        let package = operand
            .filter(|operand| operand.kind() == "identifier")
            .and_then(|operand| {
                let name = text(operand, self.source);
                // A variable can have the name of an import.
                (self.binding(call, name).is_none()).then(|| self.imports.get(name))?
            });
        Some((package.copied().unwrap_or_default(), name))
    }

    /// True when the file imports a library, or a package of it.
    fn uses(&self, library: &str) -> bool {
        self.imports.values().any(|path| {
            is_library(path, library)
                || path
                    .strip_prefix(library)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    }

    fn has_router(&self) -> bool {
        [
            "github.com/gin-gonic/gin",
            "github.com/labstack/echo",
            "github.com/gofiber/fiber",
        ]
        .iter()
        .any(|library| self.uses(library))
    }

    fn add(&self, found: &mut GoFolders, value: Node<'t>, used: FolderUse) {
        let at = line(value);
        match (self.path(value), used) {
            (Some((path, open)), used) => found.paths.push(GoPath {
                path,
                open,
                used,
                line: at,
            }),
            (None, FolderUse::Read) => lowest(&mut found.read_dynamic, at),
            (None, FolderUse::Serve(served)) => found.serve_open.push(OpenServe {
                line: at,
                at: served,
            }),
            (None, FolderUse::Hold) => {}
        }
    }

    /// One call: a read, a served folder, or a use of an embedded folder.
    fn call(&self, call: Node<'t>, found: &mut GoFolders) {
        let Some((package, name)) = self.named(call) else {
            return;
        };
        let arguments = call.child_by_field_name("arguments").map(items);
        let arguments = arguments.unwrap_or_default();
        let Some(first) = arguments.first().copied() else {
            return;
        };
        let second = arguments.get(1).copied();
        let mounted = || FolderUse::Serve(self.mounted(call).map(|m| m.path("")));
        match (package, name, second) {
            ("net/http", "Dir", _) => self.add(found, first, mounted()),
            ("net/http", "ServeFile", _) => {
                if let Some(path) = arguments.get(2) {
                    self.add(found, *path, FolderUse::Serve(None));
                }
            }
            ("net/http", "FS" | "FileServerFS", _) => self.sink(call, first, found),
            ("net/http", "ServeFileFS", _) => {
                if let Some(value) = arguments.get(2) {
                    self.sink(call, *value, found);
                }
            }
            ("os", "DirFS", _) if self.goes_to_http(call) => self.add(found, first, mounted()),
            (_, "ParseFS", _) => self.template(first, found),
            // `unindexed.Dir("static")`, `gin.Dir("static", false)`.
            (_, "Dir", _) if self.goes_to_http(call) => self.add(found, first, mounted()),
            ("github.com/gin-contrib/static", "LocalFile", _) => {
                self.add(found, first, mounted());
            }
            ("github.com/gin-contrib/static", "EmbedFolder", Some(_)) => {
                self.sink(call, call, found);
            }
            (fiber, "New", _)
                if fiber.starts_with("github.com/gofiber/fiber/")
                    && fiber.ends_with("/middleware/static") =>
            {
                self.add(found, first, mounted());
            }
            (echo, "Static", None)
                if echo.starts_with("github.com/labstack/echo")
                    && echo.ends_with("/middleware") =>
            {
                self.add(found, first, FolderUse::Serve(None));
            }
            ("", "Static" | "StaticFile", Some(folder)) if self.has_router() => {
                let at = (name == "Static")
                    .then(|| self.route(call, first))
                    .flatten();
                self.add(found, folder, FolderUse::Serve(at));
            }
            // Echo takes the file system itself; Gin takes `http.FS(…)`.
            ("", "StaticFS", Some(folder)) if self.uses("github.com/labstack/echo") => {
                self.sink(call, folder, found);
            }
            ("", "File", _) if self.has_router() => {
                let path = second.unwrap_or(first);
                if self.path(path).is_some() {
                    self.add(found, path, FolderUse::Serve(None));
                }
            }
            _ => {
                let reads = READS
                    .iter()
                    .any(|(of, names)| *of == package && names.contains(&name));
                if reads {
                    self.add(found, first, FolderUse::Read);
                }
            }
        }
    }

    /// The text of a string literal, or of a name with one.
    fn fixed(&self, node: Node<'t>) -> Option<String> {
        let node = unparen(node);
        string_literal(node, self.source).or_else(|| {
            let (value, open) = self.path(node)?;
            (!open).then_some(value)
        })
    }
}

#[cfg(test)]
mod tests;
