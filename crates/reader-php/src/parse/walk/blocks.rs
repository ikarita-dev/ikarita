use tree_sitter::Tree;

use super::super::{doc, text};
use super::{Comment, Spot, Walk};

impl Walk<'_, '_> {
    pub(super) fn block(&self, comment: &Comment) -> &str {
        &self.source[comment.range.clone()]
    }

    /// The last doc comment before the name of a declaration, with only
    /// spaces, attributes and modifiers between them (31b, D562).
    pub(super) fn above(&self, spot: &Spot) -> Option<&Comment> {
        let mut from = spot.start;
        let before = self
            .comments
            .partition_point(|comment| comment.range.end <= spot.name);
        for comment in self.comments[..before].iter().rev() {
            let inside = comment.range.start >= spot.start;
            if !inside && !self.source[comment.range.end..from].trim().is_empty() {
                return None;
            }
            if doc::is_block(self.block(comment)) {
                return Some(comment);
            }
            from = from.min(comment.range.start);
        }
        None
    }

    /// The first PHPDoc block of a file with no class, before any code,
    /// with an empty line, another block or nothing after it: else it is
    /// the block of the statement below it.
    pub(super) fn first_block(&self, tree: &Tree) -> Option<doc::Doc> {
        let mut cursor = tree.root_node().walk();
        for node in tree.root_node().children(&mut cursor) {
            match node.kind() {
                "text" | "php_tag" | "declare_statement" => {}
                "comment" => {
                    let block = text(node, self.source);
                    let rest = &self.source[node.end_byte()..];
                    let space = &rest[..rest.len() - rest.trim_start().len()];
                    let alone = space.matches('\n').count() > 1
                        || rest.trim_start().is_empty()
                        || rest.trim_start().starts_with("/**");
                    if doc::is_block(block)
                        && alone
                        && let Some(doc) = doc::of_file(block, node.start_position().row)
                    {
                        return Some(doc);
                    }
                }
                _ => return None,
            }
        }
        None
    }
}
