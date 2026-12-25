//! The parse of one Go file with `tree-sitter-go` (05a, "Rules for the
//! whole reader"): a parse only, with no type-check. A file that is not
//! UTF-8, or whose tree has an error, does not parse.

use tree_sitter::{Node, Parser, Tree};

use crate::address::GoAddress;
use crate::doc::{Comment, FileDoc, file_doc};
use crate::env::GoVariable;
use crate::folders::GoFolders;
use crate::literal::string_value;
use crate::request::{Outline, outline};

/// What the reader takes from a Go file that parses.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoFile {
    /// The name of its package clause.
    pub package: String,
    /// Each `import_spec`, in the order of the file.
    pub imports: Vec<Import>,
    /// The doc comment of the file.
    pub doc: Option<FileDoc>,
    /// The reads of environment variables (21a).
    pub variables: Vec<GoVariable>,
    /// The addresses (22a).
    pub addresses: Vec<GoAddress>,
    /// The first line of an address whose host is not a fixed text.
    pub host_dynamic: Option<u32>,
    /// The folders that the code reads or serves (28a).
    pub folders: GoFolders,
    /// The functions and their calls, for the path of a request (33e).
    pub outline: Outline,
}

/// One `import_spec`: the value of its path (`None` when the literal has
/// no value) and its line.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Import {
    pub path: Option<String>,
    /// The alias, when the file gives one.
    pub name: Option<String>,
    pub line: u32,
}

/// The parser of Go files; one for each run of the reader.
pub(crate) struct GoParser {
    parser: Parser,
}

impl GoParser {
    /// A parser with the grammar of Go.
    ///
    /// # Errors
    ///
    /// A text when the grammar does not fit the library: a defect of the
    /// tool.
    pub(crate) fn new() -> Result<Self, String> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_go::LANGUAGE.into())
            .map_err(|error| format!("the grammar of Go cannot be loaded: {error}"))?;
        Ok(GoParser { parser })
    }

    /// The facts of a file, or `None` when it does not parse.
    #[cfg(test)]
    pub(crate) fn parse(&mut self, bytes: &[u8]) -> Option<GoFile> {
        self.parse_with_tree(bytes).map(|(file, _)| file)
    }

    /// The facts of a file and its syntax tree for the patterns, or `None`
    /// when it does not parse.
    pub(crate) fn parse_with_tree(&mut self, bytes: &[u8]) -> Option<(GoFile, Syntax)> {
        let source = std::str::from_utf8(bytes).ok()?;
        let tree = self.parser.parse(source, None)?;
        let file = facts_of(&tree, source)?;
        Some((
            file,
            Syntax {
                source: source.to_owned(),
                tree,
            },
        ))
    }
}

/// The syntax tree of a file that parses, with its text.
pub(crate) struct Syntax {
    pub source: String,
    pub tree: Tree,
}

impl Syntax {
    /// The local names of the imports of the file whose path is accepted.
    pub(crate) fn names(&self, accept: fn(&str) -> bool) -> Vec<String> {
        crate::patterns::local_names(&self.tree, &self.source, accept)
    }
}

/// The facts of a tree with no error.
fn facts_of(tree: &Tree, source: &str) -> Option<GoFile> {
    let root = tree.root_node();
    if root.has_error() {
        return None;
    }
    let mut cursor = root.walk();
    let children: Vec<Node<'_>> = root.named_children(&mut cursor).collect();
    let clause = children
        .iter()
        .find(|node| node.kind() == "package_clause")?;
    let package = clause
        .named_child(0)
        .and_then(|name| name.utf8_text(source.as_bytes()).ok())?
        .to_owned();
    let comments: Vec<Comment<'_>> = children
        .iter()
        .filter(|node| node.kind() == "comment" && node.end_byte() <= clause.start_byte())
        .filter_map(|node| {
            Some(Comment {
                first_line: line_of(node.start_position().row),
                last_line: line_of(node.end_position().row),
                text: node.utf8_text(source.as_bytes()).ok()?,
            })
        })
        .collect();
    let mut imports = Vec::new();
    for node in children
        .iter()
        .filter(|node| node.kind() == "import_declaration")
    {
        import_specs(*node, source, &mut imports);
    }
    let (addresses, host_dynamic) = crate::address::addresses(tree, source);
    Some(GoFile {
        package,
        addresses,
        host_dynamic,
        folders: crate::folders::folders(tree, source, &imports),
        outline: outline(tree, source),
        imports,
        doc: file_doc(&comments, line_of(clause.start_position().row)),
        variables: crate::env::variables(tree, source),
    })
}

/// The line (from 1) of a row of tree-sitter (from 0).
pub(crate) fn line_of(row: usize) -> u32 {
    u32::try_from(row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// Each `import_spec` of an `import_declaration`, also inside an
/// `import_spec_list`.
fn import_specs(node: Node<'_>, source: &str, imports: &mut Vec<Import>) {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "import_spec" => {
                let path = child
                    .child_by_field_name("path")
                    .and_then(|path| path.utf8_text(source.as_bytes()).ok())
                    .and_then(string_value);
                let name = child
                    .child_by_field_name("name")
                    .and_then(|name| name.utf8_text(source.as_bytes()).ok())
                    .map(str::to_owned);
                imports.push(Import {
                    path,
                    name,
                    line: line_of(child.start_position().row),
                });
            }
            "import_spec_list" => import_specs(child, source, imports),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
