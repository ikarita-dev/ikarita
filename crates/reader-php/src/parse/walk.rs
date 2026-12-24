use std::collections::{HashMap, HashSet};
use std::ops::Range;

use tree_sitter::{Node, Tree};

use super::address::{addresses, has_address};
use super::collect::collect;
use super::convention::convention;
use super::errors::errors;
use super::eval::{Members, members};
use super::members::Seen;
use super::names::Names;
use super::path::{Constants, constant, define, fixed};
use super::reads::{has_read, reads};
use super::settings::{settings, words};
use super::{Call, ClassRef, PhpFile, REFERENCES, Require, asks, doc, line_of, text};

mod blocks;
mod classes;
mod imports;

/// Where the code names a class.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Naming {
    Use,
    Extends,
    Other,
}

/// The place of a declaration, for its PHPDoc block at the end.
struct Spot {
    start: usize,
    name: usize,
}

struct Comment {
    range: Range<usize>,
    row: usize,
}

struct Walk<'s, 't> {
    source: &'s str,
    file: PhpFile,
    names: Names,
    members: Members<'t>,
    constants: Constants,
    comments: Vec<Comment>,
    spots: Vec<Spot>,
    by_name: HashMap<String, usize>,
    called: HashSet<Vec<String>>,
    /// True when a comment can hold a route.
    annotated: bool,
}

/// The facts of a tree. The walk uses a cursor, not recursion, and keeps
/// the nodes above it: tree-sitter finds the parent of a node from the
/// root.
pub(super) fn facts_of(tree: &Tree, source: &str) -> PhpFile {
    let (partial, limit) = errors(tree, source);
    let mut walk = Walk {
        source,
        file: PhpFile {
            partial,
            ..PhpFile::default()
        },
        names: Names::default(),
        members: members(tree.root_node(), source),
        constants: Constants::new(),
        comments: Vec::new(),
        spots: Vec::new(),
        by_name: HashMap::new(),
        called: HashSet::new(),
        annotated: source.contains("Route(") || source.contains("@Rest\\"),
    };
    let mut cursor = tree.walk();
    let mut above: Vec<Node<'_>> = Vec::new();
    loop {
        let node = cursor.node();
        let descend = node.start_byte() < limit
            && !node.is_error()
            && walk.node(node, cursor.field_name(), &above);
        if descend && cursor.goto_first_child() {
            above.push(node);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return walk.finish(tree);
            }
            above.pop();
        }
    }
}

impl<'t> Walk<'_, 't> {
    /// Takes the facts of one node; false when its children give no more.
    fn node(&mut self, node: Node<'t>, field: Option<&str>, above: &[Node<'t>]) -> bool {
        // The name of a kind has a cost: one call for each node.
        let kind = node.kind();
        if let Some(read) = super::env::read(kind, node, self.source)
            && !self.full()
        {
            self.file.env.push(read);
        }
        let seen = Seen {
            source: self.source,
            names: &self.names,
            members: &self.members,
            above,
        };
        let in_class = kind == "method_declaration" && seen.in_class();
        seen.take(kind, node, &mut self.file);
        match kind {
            "name" | "qualified_name" | "relative_name" => {
                self.name(node, field, above);
                return false;
            }
            "comment" => self.comments.push(Comment {
                range: node.byte_range(),
                row: node.start_position().row,
            }),
            "method_declaration" if self.annotated && in_class => self.annotations(node, true),
            "namespace_definition" => {
                let name = node.child_by_field_name("name");
                self.names
                    .enter(name.map_or("", |name| text(name, self.source)));
            }
            "namespace_use_declaration" => {
                self.imports(node);
                return false;
            }
            "class_declaration"
            | "interface_declaration"
            | "trait_declaration"
            | "enum_declaration" => self.declaration(node),
            "function_definition" => {
                let inside = above.iter().any(|node| {
                    matches!(node.kind(), "method_declaration" | "function_definition")
                });
                if let (false, Some(name)) = (inside, node.child_by_field_name("name")) {
                    let full = self.names.declared(text(name, self.source));
                    self.file.functions.push(full.to_ascii_lowercase());
                }
            }
            "const_element" => {
                if let Some(name) = node.named_child(0)
                    && !above.iter().any(|node| node.kind() == "declaration_list")
                {
                    self.file.defines.push(text(name, self.source).to_owned());
                }
                if let Some((name, path)) = constant(node, self.source, &self.constants) {
                    self.constants.insert(name, path);
                }
            }
            "require_expression"
            | "require_once_expression"
            | "include_expression"
            | "include_once_expression" => self.require(node),
            "object_creation_expression" => {
                self.file.pdo.extend(super::env::pdo(node, self.source))
            }
            "member_call_expression" | "scoped_call_expression" | "member_access_expression" => {
                if let Some(word) = convention(node, self.source)
                    && !self.full()
                {
                    self.file.conventions.push(word);
                }
            }
            _ => {}
        }
        true
    }

    /// A name counts by its place: the grammar gives the same node for a
    /// class, a function, a method and a constant.
    fn name(&mut self, node: Node<'_>, field: Option<&str>, above: &[Node<'_>]) {
        let Some(parent) = above.last() else {
            return;
        };
        super::setting_names::constant(node, *parent, self.source, &mut self.file);
        let naming = match (parent.kind(), field) {
            ("base_clause", _) => {
                let anonymous = above
                    .iter()
                    .rev()
                    .nth(1)
                    .is_some_and(|node| node.kind() == "anonymous_class");
                if anonymous {
                    Naming::Other
                } else {
                    Naming::Extends
                }
            }
            (
                "class_interface_clause"
                | "use_declaration"
                | "named_type"
                | "attribute"
                | "object_creation_expression",
                _,
            )
            | ("scoped_call_expression" | "scoped_property_access_expression", Some("scope")) => {
                Naming::Other
            }
            ("class_constant_access_expression", _) if node.start_byte() == parent.start_byte() => {
                Naming::Other
            }
            ("binary_expression", Some("right")) if self.is_instanceof(*parent) => Naming::Other,
            ("function_call_expression", Some("function")) => {
                self.call(node, *parent);
                return;
            }
            _ => return,
        };
        let written = text(node, self.source);
        if matches!(
            written.to_ascii_lowercase().as_str(),
            "self" | "static" | "parent"
        ) {
            return;
        }
        let full = self.names.class(written);
        self.class(full, line_of(node), naming);
    }

    fn is_instanceof(&self, node: Node<'_>) -> bool {
        node.child_by_field_name("operator")
            .is_some_and(|sign| text(sign, self.source).eq_ignore_ascii_case("instanceof"))
    }

    fn class(&mut self, name: String, line: u32, naming: Naming) {
        let at = match self.by_name.get(&name).copied() {
            Some(at) => at,
            None if self.full() => return,
            None => {
                self.by_name.insert(name.clone(), self.file.classes.len());
                self.file.classes.push(ClassRef {
                    name,
                    line,
                    imported: false,
                    used: false,
                });
                self.file.classes.len() - 1
            }
        };
        let class = &mut self.file.classes[at];
        match naming {
            // The line of the `use` wins; PHP allows a name before it.
            Naming::Use if !class.imported => {
                class.imported = true;
                class.line = line;
            }
            Naming::Use | Naming::Extends => {}
            Naming::Other => class.used = true,
        }
    }

    fn call(&mut self, node: Node<'_>, call: Node<'_>) {
        let written = text(node, self.source);
        if written.eq_ignore_ascii_case("define")
            && let Some(name) = super::setting_names::defined(call, self.source)
        {
            self.file.defines.push(name);
        }
        if written.eq_ignore_ascii_case("define")
            && let Some((name, path)) = define(call, self.source, &self.constants)
        {
            self.constants.insert(name, path);
        }
        let names = self.names.function(written);
        if self.called.contains(&names) || self.full() {
            return;
        }
        self.called.insert(names.clone());
        self.file.calls.push(Call {
            names,
            written: written.trim_start_matches('\\').to_owned(),
            line: line_of(node),
        });
    }

    fn require(&mut self, node: Node<'_>) {
        let Some(argument) = node.named_child(0) else {
            return;
        };
        match fixed(argument, self.source, &self.constants) {
            Some(path) if !path.path.is_empty() => {
                if !self.full() {
                    self.file.requires.push(Require {
                        start: path.start,
                        path: path.path,
                        line: line_of(node),
                    });
                }
            }
            _ => {
                self.file.dynamic.get_or_insert(line_of(node));
            }
        }
    }

    /// True when the file has its most references.
    fn full(&mut self) -> bool {
        let full = self.file.classes.len()
            + self.file.calls.len()
            + self.file.requires.len()
            + self.file.conventions.len()
            + self.file.env.len()
            >= REFERENCES;
        self.file.over |= full;
        full
    }

    fn finish(mut self, tree: &Tree) -> PhpFile {
        let comments: Vec<_> = self.comments.iter().map(|c| c.range.clone()).collect();
        let address = has_address(self.source, &comments);
        let read = has_read(self.source);
        if address || read {
            let found = collect(tree, self.source);
            if address {
                addresses(&found, self.source, &mut self.file);
            }
            if read {
                reads(&found, self.source, &mut self.file);
            }
        }
        let seen = Seen {
            source: self.source,
            names: &self.names,
            members: &self.members,
            above: &[],
        };
        seen.texts(&mut self.file);
        self.file.inside.table = asks::table(&self.members, self.source);
        for at in 0..self.file.decls.len() {
            let name = self.file.decls[at].name.clone();
            self.file.decls[at].doc = self
                .above(&self.spots[at])
                .and_then(|comment| doc::of_class(self.block(comment), comment.row, &name));
        }
        if self.file.decls.is_empty() {
            self.file.doc = self.first_block(tree);
            if !self.file.partial {
                self.file.settings = settings(tree.root_node(), self.source);
                self.file.setting_words = words(tree.root_node(), self.source);
            }
        }
        self.file
    }
}
