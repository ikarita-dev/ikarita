//! The parse of one code file with tree-sitter (19a, "The parser"; 19c,
//! "The imports that count"): its imports with a fixed text, the first
//! line of each kind of import that the reader cannot follow, and its file
//! comment. The tree is walked with a cursor, not by recursion.

use serde::{Deserialize, Serialize};
use tree_sitter::{Language, Node, Parser, Tree};

use crate::address::{Collector, FoundAddress, PathCall};
use crate::doc::{FileDoc, file_doc, items};
use crate::env::{self, Variable};
use crate::handlers::{Handler, handlers};

/// The most imports of one file that count (19a).
pub(crate) const IMPORTS: usize = 10_000;

/// The kinds of a node of a type: an `import()` inside one is a type, not
/// an import (19c).
const TYPE_KINDS: [&str; 7] = [
    "type_annotation",
    "type_alias_declaration",
    "type_query",
    "type_arguments",
    "interface_declaration",
    "type_parameters",
    "lookup_type",
];

/// One import with a fixed text: its module name and the line of its
/// statement or call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Import {
    pub name: String,
    pub line: u32,
}

/// What the reader takes from one code file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct JsFile {
    pub imports: Vec<Import>,
    /// The first line of an import whose module is not a fixed text.
    pub dynamic: Option<u32>,
    /// The first line of `new URL(…, import.meta.url)` or
    /// `import.meta.glob`.
    pub loads: Option<u32>,
    /// True when the tree has an error: the file is read only in part
    /// (D229).
    pub partial: bool,
    /// True when the file has more imports than `IMPORTS`.
    pub over: bool,
    pub doc: Option<FileDoc>,
    /// The environment variables that the file reads with a fixed name
    /// (21a), in the order of the file.
    pub variables: Vec<Variable>,
    /// The first line of a read of a variable whose name is not a fixed
    /// text.
    pub env_dynamic: Option<u32>,
    /// The handlers of its `export default`, for the `main` of a Worker
    /// (21c).
    pub handlers: Vec<Handler>,
    /// The addresses of the file (22a), in the order of the file.
    pub addresses: Vec<FoundAddress>,
    /// The first line of an address whose host is not a fixed text.
    pub host_dynamic: Option<u32>,
    /// The request calls with a path of the own site (22c).
    pub path_calls: Vec<PathCall>,
    /// The names that the file exports at its top (22c).
    pub named: Vec<crate::named::Named>,
    /// The line of its first `export default`.
    pub default_export: Option<u32>,
    /// The line of the tag of the first script block of a component file
    /// in a language that the map cannot read (D378).
    pub unread: Option<u32>,
}

/// The three parsers of the reader; one for each run.
pub(crate) struct JsParser {
    javascript: Parser,
    typescript: Parser,
    tsx: Parser,
}

fn parser(language: Language, name: &str) -> Result<Parser, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&language)
        .map_err(|error| format!("the grammar of {name} cannot be loaded: {error}"))?;
    Ok(parser)
}

impl JsParser {
    /// The parsers with their grammars.
    ///
    /// # Errors
    ///
    /// A text when a grammar does not fit the library: a defect.
    pub(crate) fn new() -> Result<Self, String> {
        Ok(JsParser {
            javascript: parser(tree_sitter_javascript::LANGUAGE.into(), "JavaScript")?,
            typescript: parser(
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
                "TypeScript",
            )?,
            tsx: parser(tree_sitter_typescript::LANGUAGE_TSX.into(), "TSX")?,
        })
    }

    /// The facts of a file by the grammar of its extension.
    pub(crate) fn read(&mut self, path: &str, source: &str) -> JsFile {
        self.read_as(Grammar::of_path(path), source)
    }

    /// The facts of a text by a grammar. A JavaScript text with an error
    /// is parsed again with TSX, which reads the simple forms of Flow; the
    /// second tree counts when it has no error (19a).
    pub(crate) fn read_as(&mut self, grammar: Grammar, source: &str) -> JsFile {
        let tree = match grammar {
            Grammar::Tsx => self.tsx.parse(source, None),
            Grammar::TypeScript => self.typescript.parse(source, None),
            Grammar::JavaScript => {
                let tree = self.javascript.parse(source, None);
                if tree
                    .as_ref()
                    .is_some_and(|tree| tree.root_node().has_error())
                {
                    match self.tsx.parse(source, None) {
                        Some(second) if !second.root_node().has_error() => Some(second),
                        _ => tree,
                    }
                } else {
                    tree
                }
            }
        };
        tree.map_or_else(
            || JsFile {
                partial: true,
                ..JsFile::default()
            },
            |tree| facts_of(&tree, source),
        )
    }
}

/// The grammar of the parser for a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grammar {
    /// JavaScript, with the second parse in TSX of 19a.
    JavaScript,
    TypeScript,
    Tsx,
}

impl Grammar {
    /// The grammar of a code file by its extension.
    fn of_path(path: &str) -> Self {
        match crate::paths::extension(path) {
            Some("tsx") => Grammar::Tsx,
            Some("ts" | "mts" | "cts") => Grammar::TypeScript,
            _ => Grammar::JavaScript,
        }
    }
}

/// The line (from 1) of a node.
pub(crate) fn line_of(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// The facts of a tree.
fn facts_of(tree: &Tree, source: &str) -> JsFile {
    let root = tree.root_node();
    let error = root.has_error().then(|| first_error(tree)).flatten();
    let mut file = JsFile {
        partial: root.has_error(),
        ..JsFile::default()
    };
    let mut cursor = root.walk();
    let top: Vec<Node<'_>> = root.named_children(&mut cursor).collect();
    if file.partial {
        // Only the statements at the top whose module name has no error.
        for node in &top {
            if matches!(node.kind(), "import_statement" | "export_statement")
                && let Some(source_node) = source_of(*node)
                && !source_node.has_error()
            {
                add(&mut file, fixed_text(source_node, source), line_of(*node));
            }
        }
    } else {
        let mut collector = Collector::new(root);
        walk(tree, source, &mut file, &mut collector);
        collector.finish(source, &mut file);
        file.handlers = handlers(&top, source);
        (file.named, file.default_export) = crate::named::named(&top, source);
    }
    file.doc = file_doc(&items(&top, source), error);
    file
}

/// The first byte of the first error or missing node.
fn first_error(tree: &Tree) -> Option<usize> {
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.is_error() || node.is_missing() {
            return Some(node.start_byte());
        }
        if node.has_error() && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return None;
            }
        }
    }
}

/// Adds one import, or the line of a module that is not a fixed text.
fn add(file: &mut JsFile, name: Option<String>, line: u32) {
    match name {
        Some(name) if file.imports.len() < IMPORTS => file.imports.push(Import { name, line }),
        Some(_) => file.over = true,
        None => {
            file.dynamic.get_or_insert(line);
        }
    }
}

/// The module name of an `import` or `export … from` statement.
fn source_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("source").or_else(|| {
        let mut cursor = node.walk();
        node.named_children(&mut cursor)
            .find(|child| child.kind() == "import_require_clause")
            .and_then(|clause| clause.child_by_field_name("source"))
    })
}

/// Each node of a tree with no error, in the order of the file.
fn walk<'t>(tree: &'t Tree, source: &'t str, file: &mut JsFile, collector: &mut Collector<'t>) {
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        match node.kind() {
            "import_statement" | "export_statement" => {
                if let Some(source_node) = source_of(node) {
                    add(file, fixed_text(source_node, source), line_of(node));
                }
            }
            "call_expression" => call(node, source, file),
            "new_expression" if is_new_url(node, source) => {
                file.loads.get_or_insert(line_of(node));
            }
            _ => {}
        }
        env::node(node, source, file);
        collector.node(node, source);
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// A call of `require`, of `import()` or of `import.meta.glob`.
fn call(node: Node<'_>, source: &str, file: &mut JsFile) {
    let Some(function) = node.child_by_field_name("function") else {
        return;
    };
    let first = node
        .child_by_field_name("arguments")
        .and_then(|arguments| arguments.named_child(0));
    match function.kind() {
        "identifier" if text(function, source) == "require" => {
            add(
                file,
                first.and_then(|arg| fixed_text(arg, source)),
                line_of(node),
            );
        }
        "import" if !in_a_type(node) => {
            add(
                file,
                first.and_then(|arg| fixed_text(arg, source)),
                line_of(node),
            );
        }
        "member_expression" if is_meta(function, source, "glob") => {
            file.loads.get_or_insert(line_of(node));
        }
        _ => {}
    }
}

/// True for `import.meta.<property>`.
fn is_meta(node: Node<'_>, source: &str, property: &str) -> bool {
    node.child_by_field_name("object")
        .is_some_and(|object| object.kind() == "meta_property")
        && node
            .child_by_field_name("property")
            .is_some_and(|name| text(name, source) == property)
}

/// True for `new URL(…, import.meta.url)`.
fn is_new_url(node: Node<'_>, source: &str) -> bool {
    let constructor = node.child_by_field_name("constructor");
    if !constructor.is_some_and(|c| text(c, source) == "URL") {
        return false;
    }
    let Some(arguments) = node.child_by_field_name("arguments") else {
        return false;
    };
    let mut cursor = arguments.walk();
    arguments
        .named_children(&mut cursor)
        .any(|arg| arg.kind() == "member_expression" && is_meta(arg, source, "url"))
}

/// True when a node of a type holds the node.
fn in_a_type(node: Node<'_>) -> bool {
    let mut next = node.parent();
    while let Some(parent) = next {
        if TYPE_KINDS.contains(&parent.kind()) {
            return true;
        }
        next = parent.parent();
    }
    false
}

/// The text of a node.
pub(crate) fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    source.get(node.byte_range()).unwrap_or_default()
}

/// The value of a string, or of a template with no `${}`; `None` for each
/// other argument.
pub(crate) fn fixed_text(node: Node<'_>, source: &str) -> Option<String> {
    if !matches!(node.kind(), "string" | "template_string") {
        return None;
    }
    let mut value = String::new();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "string_fragment" => value.push_str(text(child, source)),
            "escape_sequence" => value.push_str(&crate::literal::escape(text(child, source))),
            _ => return None,
        }
    }
    Some(value)
}

#[cfg(test)]
mod tests;
