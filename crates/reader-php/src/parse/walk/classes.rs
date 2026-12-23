use tree_sitter::Node;

use super::super::{Decl, annotation, line_of, text};
use super::{Spot, Walk};

impl Walk<'_, '_> {
    pub(super) fn declaration(&mut self, node: Node<'_>) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let mut extends = Vec::new();
        let mut modifier = node.kind() != "class_declaration";
        let mut cursor = node.walk();
        for clause in node.named_children(&mut cursor) {
            modifier |= clause.kind() == "abstract_modifier";
            if clause.kind() != "base_clause" {
                continue;
            }
            let mut inner = clause.walk();
            for base in clause.named_children(&mut inner) {
                extends.push(self.names.class(text(base, self.source)));
            }
        }
        self.file.decls.push(Decl {
            name: self.names.declared(text(name, self.source)),
            line: line_of(name),
            is_abstract: modifier,
            extends,
            doc: None,
            methods: Vec::new(),
            attributes: Vec::new(),
            texts: Vec::new(),
        });
        self.spots.push(Spot {
            start: node.start_byte(),
            name: name.start_byte(),
        });
        if self.annotated {
            self.annotations(node, false);
        }
    }

    /// The routes of the doc comment above a class or a method.
    pub(super) fn annotations(&mut self, node: Node<'_>, method: bool) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let spot = Spot {
            start: node.start_byte(),
            name: name.start_byte(),
        };
        let Some(comment) = self.above(&spot) else {
            return;
        };
        let line = u32::try_from(comment.row + 1).unwrap_or(u32::MAX);
        let method = method.then(|| text(name, self.source));
        let found = annotation::routes(self.block(comment), line, method, &self.names);
        if let Some(decl) = self.file.decls.last_mut() {
            decl.attributes.extend(found);
        }
    }
}
