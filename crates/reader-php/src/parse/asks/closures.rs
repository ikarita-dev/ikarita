//! What the closures of a call get: a row of a list, or the query of the object (35a).

use tree_sitter::Node;

use super::{Ask, Asks, Var};
use crate::parse::inside::property;
use crate::parse::text;

/// The calls whose closure gets each row, and those whose closure gets the
/// same query.
const EACH: [&str; 9] = [
    "chunk",
    "chunkbyid",
    "each",
    "every",
    "filter",
    "flatmap",
    "map",
    "reject",
    "sortby",
];
const SAME: [&str; 6] = ["orwhere", "tap", "unless", "when", "where", "wherenot"];

impl Asks<'_, '_, '_> {
    /// The first parameter of each closure of a call gets a row or the
    /// query of the object.
    pub(super) fn closures(&mut self, call: Node<'_>, of: u32, method: &str) {
        let Some(list) = call.child_by_field_name("arguments") else {
            return;
        };
        for at in 0..u32::try_from(list.named_child_count()).unwrap_or(0).min(4) {
            let value = list.named_child(at).and_then(|arg| arg.named_child(0));
            let Some(closure) = value
                .filter(|value| matches!(value.kind(), "anonymous_function" | "arrow_function"))
            else {
                continue;
            };
            let first = closure
                .child_by_field_name("parameters")
                .and_then(|list| list.named_child(0)?.child_by_field_name("name"));
            let Some(name) = first.map(|name| property(text(name, self.seen.source))) else {
                continue;
            };
            let ask = if EACH.contains(&method) {
                Ask::Row(of)
            } else if SAME.contains(&method) {
                Ask::Query(of)
            } else {
                continue;
            };
            if let Some(at) = self.push(ask) {
                self.inside.room.vars.insert(name, Var::At(at));
            }
        }
    }
}
