//! What the closures of a call get: a row of a list, or the query of the object (35a).

use std::collections::HashMap;

use tree_sitter::Node;

use super::joins::Part;
use super::{Ask, Asks, Room, Var};
use crate::parse::inside::{property, type_of};
use crate::parse::{fixed_text, text};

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

/// The calls whose closure gets the query of the relation that they name.
const RELATED: [&str; 14] = [
    "contain",
    "innerjoinwith",
    "leftjoinwith",
    "load",
    "loadcount",
    "loadmissing",
    "matching",
    "notmatching",
    "orwherehas",
    "wheredoesnthave",
    "wherehas",
    "with",
    "withcount",
    "withwherehas",
];

/// The variables outside a closure: they come back at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Outside {
    end: usize,
    vars: HashMap<String, Var>,
    parts: HashMap<String, Vec<Part>>,
}

pub(super) fn is_closure(node: Node<'_>) -> bool {
    matches!(node.kind(), "anonymous_function" | "arrow_function")
}

impl Room {
    /// A node comes: the closures that end before it are closed.
    pub(super) fn close(&mut self, node: Node<'_>) {
        while let Some(outside) = self.outside.pop_if(|own| own.end <= node.start_byte()) {
            self.vars = outside.vars;
            self.parts = outside.parts;
        }
    }

    /// A closure has its own variables. Each parameter hides the variable
    /// with its name, and the first one gets what the call gives.
    pub(super) fn open(&mut self, closure: Node<'_>, source: &str) {
        self.outside.push(Outside {
            end: closure.end_byte(),
            vars: self.vars.clone(),
            parts: self.parts.clone(),
        });
        let Some(list) = closure.child_by_field_name("parameters") else {
            return;
        };
        let mut given = self.given.remove(&closure.id());
        let mut cursor = list.walk();
        for parameter in list.named_children(&mut cursor) {
            if let Some(name) = parameter.child_by_field_name("name") {
                let name = property(text(name, source));
                self.parts.remove(&name);
                match given.take() {
                    Some(at) => self.vars.insert(name, Var::At(at)),
                    None => self.vars.remove(&name),
                };
            }
        }
    }
}

impl Asks<'_, '_, '_> {
    /// `foreach ($orders as $order)`: the variable is one row of the list.
    pub(super) fn rows(&mut self, node: Node<'_>) {
        let (Some(list), Some(item)) = (node.named_child(0), node.named_child(1)) else {
            return;
        };
        let item = match item.kind() {
            "pair" => item.named_child(1),
            _ => Some(item),
        };
        if let Some(item) = item.filter(|item| item.kind() == "variable_name")
            && let Some(list) = self.value(list, 0)
            && let Some(row) = self.push(Ask::Row(list))
        {
            let name = property(text(item, self.seen.source));
            self.inside.room.vars.insert(name, Var::At(row));
        }
    }

    /// The first parameter of each closure of a call gets a row or the
    /// query of the object.
    pub(super) fn closures(&mut self, call: Node<'_>, of: u32, method: &str) {
        let Some(list) = call.child_by_field_name("arguments") else {
            return;
        };
        if RELATED.contains(&method) {
            self.related(list, of);
            return;
        }
        for at in 0..u32::try_from(list.named_child_count()).unwrap_or(0).min(4) {
            let value = list.named_child(at).and_then(|arg| arg.named_child(0));
            let Some(closure) = value.filter(|value| is_closure(*value)) else {
                continue;
            };
            let ask = if EACH.contains(&method) {
                Ask::Row(of)
            } else if SAME.contains(&method) {
                Ask::Query(of)
            } else {
                continue;
            };
            self.give(closure, ask);
        }
    }

    /// `transaction(function (): Order { … })` gives what its closure gives.
    pub(super) fn returned(&mut self, call: Node<'_>) -> Option<u32> {
        let name = call.child_by_field_name("name")?;
        let name = text(name, self.seen.source).to_ascii_lowercase();
        let closure = super::first(call).filter(|value| is_closure(*value))?;
        let known = ["transaction", "transactional"].contains(&name.as_str());
        let given = closure.child_by_field_name("return_type");
        let class = type_of(given.filter(|_| known)?, self.seen)?;
        self.push(Ask::Object(class))
    }

    /// The value of the first parameter of a closure.
    fn give(&mut self, closure: Node<'_>, ask: Ask) {
        if let Some(at) = self.push(ask) {
            self.inside.room.given.insert(closure.id(), at);
        }
    }

    /// `whereHas('lines', fn ($lines) => …)` and
    /// `with(['lines' => fn ($lines) => …])`.
    fn related(&mut self, list: Node<'_>, of: u32) {
        let argument = |at: u32| list.named_child(at).and_then(|item| item.named_child(0));
        let Some(first) = argument(0) else {
            return;
        };
        let mut pairs = vec![(Some(first), argument(1))];
        if first.kind() == "array_creation_expression" {
            let mut cursor = first.walk();
            let items = first.named_children(&mut cursor);
            pairs.extend(items.map(|item| (item.named_child(0), item.named_child(1))));
        }
        for (name, closure) in pairs {
            let name = name.and_then(|name| fixed_text(name, self.seen.source));
            if let (Some(name), Some(closure)) = (name, closure)
                && is_closure(closure)
            {
                self.give(closure, Ask::Related(of, name));
            }
        }
    }
}
