//! The parse of one code file with tree-sitter (19a, "The parser"; 19c,
//! "The imports that count"): its imports with a fixed text, the first
//! line of each kind of import that the reader cannot follow, and its file
//! comment. The tree is walked with a cursor, not by recursion.

use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Tree};

use crate::address::{Collector, FoundAddress, PathCall};
use crate::doc::{FileDoc, file_doc, items};
use crate::env::{self, Variable};
use crate::handlers::{Handler, handlers};

/// The most imports of one file that count (19a).
pub(crate) const IMPORTS: usize = 10_000;

/// The kinds of a node of a type: an `import()` inside one is a type, not
/// an import (19c).
pub(crate) const TYPE_KINDS: [&str; 7] = [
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
    #[serde(deserialize_with = "crate::exact::list")]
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
    /// The same calls with their whole path, and the calls of a function that
    /// can pass a path on to a request.
    pub route_calls: Vec<crate::address::RouteCall>,
    pub passes: Vec<crate::address::Passes>,
    /// The names that its imports take, and the ones that it gives to an
    /// element of JSX.
    pub taken: Vec<crate::taken::Taken>,
    pub given: Vec<crate::taken::Given>,
    /// Where it sets up a sign-in library.
    pub signs_in: Vec<crate::sign_in::SetUp>,
    pub adapter: Option<crate::sign_in::adapter::Adapter>,
    /// The names that the file exports at its top (22c).
    pub named: Vec<crate::named::Named>,
    /// The functions at its top, exported or not.
    pub functions: Vec<String>,
    /// The line of its first `export default`.
    pub default_export: Option<u32>,
    /// Its statements at the top, and the names that it gives from another
    /// place.
    #[serde(deserialize_with = "crate::exact::list")]
    pub blocks: Vec<crate::blocks::Block>,
    pub exports: Vec<crate::blocks::Export>,
    /// The line of the tag of the first script block of a component file
    /// in a language that the map cannot read (D378).
    pub unread: Option<u32>,
    /// The paths that its calls read (28a), in the order of the file.
    pub reads: Vec<crate::read_calls::FoundRead>,
    /// The first line of a read whose path is not a fixed text.
    pub read_dynamic: Option<u32>,
    /// The side that `"use client"` or `"use server"` proves.
    pub side: Option<crate::data_calls::Side>,
    /// The tables that the file declares, and the calls that can be queries.
    pub tables: Vec<crate::data_calls::TableOfCode>,
    pub queries: Vec<crate::data_calls::Query>,
    pub relations: Vec<crate::relations::Relation>,
    /// The lines of the queries whose table the reader does not read: a text
    /// of SQL, or a name in a text.
    pub open: Vec<u32>,
    /// The lines that ask an address of a variable, with its name.
    pub blind: Vec<(u32, String)>,
    /// The paths that the code before the routes says it runs for.
    pub matcher: Option<crate::data_calls::Matcher>,
}

/// The line (from 1) of a node.
pub(crate) fn line_of(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// The facts of a tree.
pub(super) fn facts_of(tree: &Tree, source: &str) -> JsFile {
    let root = tree.root_node();
    let error = first_error(root);
    let mut file = JsFile {
        partial: root.has_error(),
        ..JsFile::default()
    };
    let mut cursor = root.walk();
    let top: Vec<Node<'_>> = root.named_children(&mut cursor).collect();
    let mut collector = Collector::new(root);
    let mut good = top.clone();
    if file.partial {
        // The statements with no error count, and the module name of the
        // others.
        for node in &top {
            if !node.has_error() {
                walk(*node, source, &mut file, &mut collector);
            } else if matches!(node.kind(), "import_statement" | "export_statement")
                && let Some(source_node) = source_of(*node)
                && !source_node.has_error()
            {
                add(&mut file, fixed_text(source_node, source), line_of(*node));
            }
        }
        good.retain(|node| !node.has_error());
    } else {
        walk(root, source, &mut file, &mut collector);
    }
    crate::read_calls::reads(&good, source, &collector, &mut file);
    collector.finish(source, &mut file);
    file.handlers = handlers(&good, source);
    file.matcher = crate::data_calls::matcher(&good, source);
    // Only a name of another file can be a server action of it.
    let taken: std::collections::HashSet<&str> =
        file.taken.iter().map(|own| own.local.as_str()).collect();
    file.given.retain(|own| taken.contains(own.local.as_str()));
    file.signs_in = crate::sign_in::set_ups(&good, source, &file);
    file.adapter = crate::sign_in::adapter::adapter(&good, source, &file);
    crate::blocks::blocks(&good, source, &mut file);
    let functions = good
        .iter()
        .filter_map(|own| crate::named::function(*own, source));
    file.functions = functions.map(str::to_owned).collect();
    (file.named, file.default_export) = crate::named::named(&top, source);
    file.side = crate::data_calls::side(&top, source);
    file.doc = file_doc(&items(&top, source), error);
    file
}

/// The first byte of the first error or missing node below a node.
pub(crate) fn first_error(from: Node<'_>) -> Option<usize> {
    if !from.has_error() {
        return None;
    }
    let mut cursor = from.walk();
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
pub(crate) fn source_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("source").or_else(|| {
        let mut cursor = node.walk();
        node.named_children(&mut cursor)
            .find(|child| child.kind() == "import_require_clause")
            .and_then(|clause| clause.child_by_field_name("source"))
    })
}

/// Each node below one with no error, in the order of the file.
fn walk<'t>(from: Node<'t>, source: &'t str, file: &mut JsFile, collector: &mut Collector<'t>) {
    let mut cursor = from.walk();
    loop {
        let node = cursor.node();
        match node.kind() {
            "import_statement" | "export_statement" => {
                if let Some(source_node) = source_of(node) {
                    add(file, fixed_text(source_node, source), line_of(node));
                    crate::taken::import(node, source_node, source, file);
                }
            }
            "jsx_attribute" => crate::taken::attribute(node, source, file),
            "call_expression" => {
                call(node, source, file);
                crate::data_calls::open(node, source, file);
                crate::data_calls::blind(node, source, file);
                crate::data_calls::node(node, source, file);
                crate::relations::relations(node, source, file);
            }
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
pub(crate) fn is_meta(node: Node<'_>, source: &str, property: &str) -> bool {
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

mod grammar;
mod jsx_text;
mod tagged;

pub(crate) use grammar::{Grammar, JsParser};

#[cfg(test)]
mod data_tests;
#[cfg(test)]
mod jsx_text_tests;
#[cfg(test)]
mod tagged_tests;
#[cfg(test)]
mod tests;
