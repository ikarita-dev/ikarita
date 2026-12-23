use tree_sitter::Node;

use super::super::line_of;
use super::super::names::imported;
use super::{Naming, Walk};

impl Walk<'_, '_> {
    pub(super) fn imports(&mut self, node: Node<'_>) {
        for import in imported(node, self.source) {
            self.names
                .import(import.function, &import.name, import.alias);
            if !import.function {
                self.class(import.name, line_of(import.node), Naming::Use);
            }
        }
    }
}
