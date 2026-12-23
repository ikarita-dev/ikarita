use tree_sitter::Node;

use super::super::{line_of, text};
use super::{Naming, Walk};

impl Walk<'_> {
    /// `use A\B;`, `use A\B as C, D;`, `use A\{B, function c};`.
    pub(super) fn imports(&mut self, node: Node<'_>) {
        let mut prefix = None;
        let mut function = false;
        let mut constant = false;
        let mut clauses = Vec::new();
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            match child.kind() {
                "function" => function = true,
                "const" => constant = true,
                "namespace_name" => prefix = Some(text(child, self.source)),
                "namespace_use_clause" => clauses.push(child),
                "namespace_use_group" => {
                    let mut inner = child.walk();
                    clauses.extend(
                        child
                            .named_children(&mut inner)
                            .filter(|clause| clause.kind() == "namespace_use_clause"),
                    );
                }
                _ => {}
            }
        }
        for clause in clauses {
            let mut function = function;
            let mut constant = constant;
            let mut name = None;
            let mut inner = clause.walk();
            for child in clause.children(&mut inner) {
                match child.kind() {
                    "function" => function = true,
                    "const" => constant = true,
                    "name" | "qualified_name" | "namespace_name" if name.is_none() => {
                        name = Some(text(child, self.source));
                    }
                    _ => {}
                }
            }
            let Some(name) = name.filter(|_| !constant) else {
                continue;
            };
            let full = match prefix {
                Some(prefix) => format!("{prefix}\\{name}"),
                None => name.to_owned(),
            };
            let full = full.trim_start_matches('\\');
            let alias = clause
                .child_by_field_name("alias")
                .map(|alias| text(alias, self.source));
            self.names.import(function, full, alias);
            if !function {
                self.class(full.to_owned(), line_of(clause), Naming::Use);
            }
        }
    }
}
